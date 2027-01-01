//! An OTA update of one device (herdsman `updateOta` / `OtaSession`): choose the image, answer
//! the device's query, serve the image blocks, finish the upgrade.

use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use tokio::time::Instant;

use super::image::{BlockRequest, block, block_response, manufacturer};
use super::{
    Check, Current, DataSettings, Image, Session, Source, UpdateState, Worker, next_frame,
    ota_endpoint,
};
use devices::OtaExtraMetas;
use model::database::{Change, DeviceRecord};
use protocol::ota::{CLUSTER, cmd, status};
use protocol::types::Ieee;
use protocol::zcl::Reader;
use zigbee::OtaFrame;

/// How often progress is logged and published during a transfer.
const PROGRESS_INTERVAL: Duration = Duration::from_secs(30);
/// How long to wait for the device to announce itself with the new firmware.
const ANNOUNCE_TIMEOUT: Duration = Duration::from_secs(120);

/// The device a transfer is for.
struct Target {
    ieee: Ieee,
    name: String,
    dev: Arc<DeviceRecord>,
}

/// `OtaSession`: vendor specific timeouts and the defaults of unset values.
fn session_settings(mut settings: DataSettings, image: &Image) -> DataSettings {
    match image.manufacturer_code {
        manufacturer::BOSCH => settings.request_timeout = Duration::from_secs(3600),
        manufacturer::LEGRAND => settings.request_timeout = Duration::from_secs(30 * 60),
        manufacturer::COOLKIT if image.image_type == 8199 => {
            settings.request_timeout = Duration::from_secs(3600);
        }
        _ => {}
    }
    if settings.request_timeout.is_zero() {
        settings.request_timeout = Duration::from_millis(150_000);
    }
    if settings.base_size == 0 {
        settings.base_size = 50;
    }
    settings
}

/// Query Next Image Response: the image when one is available.
fn query_response(image: Option<&Image>) -> Vec<u8> {
    let Some(i) = image else {
        return vec![status::NO_IMAGE_AVAILABLE];
    };
    let mut p = vec![status::SUCCESS];
    p.extend_from_slice(&i.manufacturer_code.to_le_bytes());
    p.extend_from_slice(&i.image_type.to_le_bytes());
    p.extend_from_slice(&i.file_version.to_le_bytes());
    p.extend_from_slice(&i.total_size.to_le_bytes());
    p
}

/// Upgrade End Response: upgrade right away (current time 0, upgrade time 1).
fn upgrade_end_response(image: &Image) -> Vec<u8> {
    let mut p = image.manufacturer_code.to_le_bytes().to_vec();
    p.extend_from_slice(&image.image_type.to_le_bytes());
    p.extend_from_slice(&image.file_version.to_le_bytes());
    // currentTime 0: the device uses upgradeTime as an offset
    p.extend_from_slice(&0u32.to_le_bytes());
    p.extend_from_slice(&1u32.to_le_bytes());
    p
}

impl Worker {
    /// `updateOta` + zigbee2mqtt `#update`: returns `(from, to)` file versions, `to` is `None` when
    /// no image is available. `query` is the device's Query Next Image Request when it asked
    /// (scheduled update), otherwise it is asked with an Image Notify.
    pub(super) async fn update(
        &self,
        ieee: Ieee,
        source: &Source,
        settings: DataSettings,
        session: &mut Session,
        query: Option<OtaFrame>,
    ) -> Result<(u32, Option<u32>)> {
        let target = Target {
            ieee,
            name: self.cx.friendly_name(ieee),
            dev: self.device(ieee)?,
        };
        let extra = self
            .cx
            .definition_for(&target.dev)
            .and_then(|d| d.ota.clone())
            .unwrap_or_default();
        let (current, query) = match query {
            Some(query) => (Current::parse(&query.payload)?, query),
            None => {
                let endpoint = ota_endpoint(&target.dev)?;
                self.notify(&target.dev, endpoint, session).await?
            }
        };

        let image = match self.choose_image(&target, source, &current, &extra).await {
            Ok(image) => image,
            Err(e) => {
                let _ = self.answer_query(&target, &query, None).await;
                return Err(e);
            }
        };
        // with an image, the answer starts the block requests
        self.answer_query(&target, &query, image.as_ref()).await?;
        let Some(image) = image else {
            let check = Check {
                available: false,
                current,
                meta: None,
            };
            self.publish_update(ieee, UpdateState::Checked(&check), None, None);
            return Ok((current.file_version, None));
        };

        let settings = session_settings(settings, &image);
        let started = Instant::now();
        let end = (self.transfer_blocks(&target, &image, settings, session)).await?;
        self.finish_upgrade(&target, &image, current, end, started, session)
            .await?;
        Ok((current.file_version, Some(image.file_version)))
    }

    /// The image to install: an image file given by `source`, or the newest (oldest for a
    /// downgrade) matching image of the index. `None` when there is no newer (older) image or
    /// it cannot be loaded.
    async fn choose_image(
        &self,
        target: &Target,
        source: &Source,
        current: &Current,
        extra: &OtaExtraMetas,
    ) -> Result<Option<Image>> {
        let ieee = target.ieee;
        if let Some(url) = source.url.as_deref().filter(|u| !u.ends_with(".json")) {
            return Ok(match self.load_image(url, None).await {
                Ok(i) => {
                    let newer = if source.downgrade {
                        current.file_version > i.file_version
                    } else {
                        current.file_version < i.file_version
                    };
                    newer.then_some(i)
                }
                Err(e) => {
                    tracing::error!(
                        "Failed to parse OTA image from '{url}' for {ieee}, aborting ({e:#})"
                    );
                    None
                }
            });
        }
        // an index (zigbee-OTA, or `url`)
        match self
            .check_current(source, current, &target.dev, extra)
            .await?
        {
            Check {
                available: true,
                meta: Some(meta),
                ..
            } => match self.load_image(&meta.url, meta.sha512.as_deref()).await {
                Ok(i) => Ok(Some(i)),
                Err(e) => {
                    tracing::error!("Failed to parse OTA image for {ieee}, aborting ({e:#})");
                    Ok(None)
                }
            },
            _ => {
                let kind = if source.downgrade {
                    "downgrade"
                } else {
                    "upgrade"
                };
                tracing::info!("No OTA {kind} image currently available for {ieee}");
                Ok(None)
            }
        }
    }

    /// Answers the device's Query Next Image Request.
    async fn answer_query(
        &self,
        target: &Target,
        query: &OtaFrame,
        image: Option<&Image>,
    ) -> Result<()> {
        let response = query_response(image);
        self.send(
            &target.dev,
            query.endpoint,
            cmd::QUERY_NEXT_IMAGE_RESPONSE,
            Some(query.tsn),
            response,
            None,
        )
        .await
    }

    /// Serves Image Block / Page Requests until the device sends its Upgrade End Request,
    /// which is returned.
    async fn transfer_blocks(
        &self,
        target: &Target,
        image: &Image,
        settings: DataSettings,
        session: &mut Session,
    ) -> Result<OtaFrame> {
        let ieee = target.ieee;
        let blocks = image.total_size.div_ceil(u32::from(settings.base_size));
        let per_sec = if settings.response_delay.is_zero() {
            20.0
        } else {
            1000.0 / settings.response_delay.as_millis() as f64
        };
        let estimate = f64::from(blocks) / per_sec;
        tracing::info!(
            "OTA update of '{}' estimated at {estimate:.0} seconds ({blocks} chunks, {per_sec:.2} per second)",
            target.name
        );
        self.publish_update(ieee, UpdateState::Updating, Some(0.0), Some(estimate));

        let started = Instant::now();
        let mut last_block = Instant::now() - settings.response_delay;
        let mut last_progress = Instant::now();
        loop {
            let commands = [
                cmd::IMAGE_BLOCK_REQUEST,
                cmd::IMAGE_PAGE_REQUEST,
                cmd::UPGRADE_END_REQUEST,
            ];
            let frame = next_frame(session, &commands, settings.request_timeout).await.map_err(|e| {
                anyhow!("Device {ieee} did not start/finish firmware download after being notified. ({e})")
            })?;
            if frame.command == cmd::UPGRADE_END_REQUEST {
                return Ok(frame);
            }
            let req = BlockRequest::parse(frame.command, &frame.payload)?;
            let page_size = u32::from(req.page_size);
            let mut page_offset = 0;
            loop {
                // throttle
                let wait = settings.response_delay.saturating_sub(last_block.elapsed());
                if !wait.is_zero() {
                    tokio::time::sleep(wait).await;
                }
                last_block = Instant::now();
                if session.abort.is_cancelled() {
                    let abort = vec![status::ABORT];
                    let _ = self
                        .send(
                            &target.dev,
                            frame.endpoint,
                            cmd::IMAGE_BLOCK_RESPONSE,
                            Some(frame.tsn),
                            abort,
                            None,
                        )
                        .await;
                    bail!("OTA for device {ieee} was aborted");
                }
                let (offset, data) = block(image, &req, page_offset, page_size, settings.base_size);
                let response = block_response(&req, offset, &data);
                match self
                    .send(
                        &target.dev,
                        frame.endpoint,
                        cmd::IMAGE_BLOCK_RESPONSE,
                        Some(frame.tsn),
                        response,
                        None,
                    )
                    .await
                {
                    Ok(()) => {
                        page_offset +=
                            u32::try_from(data.len()).expect("block larger than 255 bytes");
                    }
                    Err(e) => tracing::debug!("Image block response failed for {ieee}: {e:#}"),
                }
                if last_progress.elapsed() > PROGRESS_INTERVAL {
                    self.report_progress(target, image, req.file_offset, started);
                    last_progress = Instant::now();
                }
                if page_size == 0 || page_offset >= page_size || data.is_empty() {
                    break;
                }
            }
        }
    }

    /// Logs and publishes the progress at `file_offset`.
    fn report_progress(&self, target: &Target, image: &Image, file_offset: u32, started: Instant) {
        let bytes_per_sec = f64::from(file_offset) / started.elapsed().as_secs_f64();
        if bytes_per_sec <= 0.0 {
            return;
        }
        let percent =
            (f64::from(file_offset) / f64::from(image.total_size) * 10_000.0).round() / 100.0;
        let remaining =
            f64::from(image.total_size - file_offset.min(image.total_size)) / bytes_per_sec;
        tracing::info!(
            "OTA update of '{}' at {percent}%, {remaining:.0} seconds remaining",
            target.name
        );
        self.publish_update(
            target.ieee,
            UpdateState::Updating,
            Some(percent),
            Some(remaining),
        );
    }

    /// Handles the Upgrade End Request: tells the device to switch to the new image, waits for
    /// its announce and schedules a new interview (new firmware can bring new features).
    async fn finish_upgrade(
        &self,
        target: &Target,
        image: &Image,
        current: Current,
        end: OtaFrame,
        started: Instant,
        session: &Session,
    ) -> Result<()> {
        let ieee = target.ieee;
        let end_status = Reader::new(&end.payload).u8().unwrap_or(0xff);
        if end_status != status::SUCCESS {
            // the server sends a default response (success) and waits for the client to restart
            let _ = self
                .cx
                .send_default_response(
                    target.dev.nwk_addr,
                    end.endpoint,
                    CLUSTER,
                    cmd::UPGRADE_END_REQUEST,
                    end.tsn,
                    protocol::zcl::status::SUCCESS,
                )
                .await;
            bail!(
                "OTA update of {ieee} failed with reason: {}",
                protocol::zcl::status::status_name(end_status)
            );
        }
        // listening before the response: the device may announce right after it
        let announced = session.announce.notified();
        tokio::pin!(announced);
        announced.as_mut().enable();
        self.send(
            &target.dev,
            end.endpoint,
            cmd::UPGRADE_END_RESPONSE,
            Some(end.tsn),
            upgrade_end_response(image),
            None,
        )
        .await
        .context("OTA upgrade end response failed")?;
        self.publish_update(ieee, UpdateState::Updating, Some(100.0), Some(0.0));
        tracing::info!(
            "Update of '{}' successful ({} seconds). Waiting for device announce...",
            target.name,
            started.elapsed().as_secs()
        );
        if tokio::time::timeout(ANNOUNCE_TIMEOUT, announced)
            .await
            .is_err()
        {
            tracing::debug!(
                "Timed out waiting for device announce for {ieee}, OTA update considered finished."
            );
        }
        // only a successful update cancels a scheduled one
        self.cx
            .update_device(ieee, Change::Volatile, |d| d.scheduled_ota = None);
        let to = Current {
            file_version: image.file_version,
            image_type: image.image_type,
            manufacturer_code: image.manufacturer_code,
            ..current
        };
        let check = Check {
            available: false,
            current: to,
            meta: None,
        };
        self.publish_update(ieee, UpdateState::Checked(&check), None, None);
        tracing::info!(
            "Device '{}' was OTA updated from '{}' to '{}'",
            target.name,
            current.file_version,
            image.file_version
        );

        // zigbee2mqtt (`otaUpdate.ts`) re-interviews and re-configures after an update; this
        // only re-configures, on purpose: a sleeping end device would fail the interview and be
        // left with `interview_state: FAILED` (a documented difference)
        self.cx.reconfigure(ieee);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image(manufacturer_code: u16, image_type: u16) -> Image {
        Image {
            manufacturer_code,
            image_type,
            file_version: 2,
            total_size: 100,
            raw: vec![],
        }
    }

    fn settings(request_timeout_ms: u64, base_size: u8) -> DataSettings {
        DataSettings {
            request_timeout: Duration::from_millis(request_timeout_ms),
            response_delay: Duration::ZERO,
            base_size,
        }
    }

    #[test]
    fn session_settings_follow_herdsman() {
        let s = session_settings(settings(0, 0), &image(0x1286, 1));
        assert_eq!(
            (s.request_timeout, s.base_size),
            (Duration::from_millis(150_000), 50)
        );
        let s = session_settings(settings(1000, 40), &image(0x1286, 1));
        assert_eq!(
            (s.request_timeout, s.base_size),
            (Duration::from_secs(1), 40)
        );
        let s = session_settings(settings(1000, 40), &image(manufacturer::BOSCH, 1));
        assert_eq!(s.request_timeout, Duration::from_secs(3600));
        let s = session_settings(settings(1000, 40), &image(manufacturer::COOLKIT, 8199));
        assert_eq!(s.request_timeout, Duration::from_secs(3600));
    }

    #[test]
    fn query_and_end_responses() {
        assert_eq!(query_response(None), [status::NO_IMAGE_AVAILABLE]);
        let i = Image {
            manufacturer_code: 0x1286,
            image_type: 0x2007,
            file_version: 0x1009,
            total_size: 262,
            raw: vec![],
        };
        assert_eq!(
            query_response(Some(&i)),
            [
                0, 0x86, 0x12, 0x07, 0x20, 0x09, 0x10, 0, 0, 0x06, 0x01, 0, 0
            ]
        );
        assert_eq!(
            upgrade_end_response(&i),
            [
                0x86, 0x12, 0x07, 0x20, 0x09, 0x10, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0
            ]
        );
    }
}
