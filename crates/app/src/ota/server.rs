//! The extension's task: it owns the sessions in progress and the last checks, routes the
//! genOta commands and announces of devices to their sessions, and starts the work of requests
//! and of queries devices send on their own.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use tokio::sync::{Notify, mpsc};
use tokio_util::sync::CancellationToken;

use super::request::QueryAnswer;
use super::{
    Command, FRAMES_QUEUED, OtaError, OtaReply, OtaRequest, Session, Source, UpdateState, Worker,
};
use crate::{Event, Events, ExtensionCx};
use devices::Fields;
use model::util::now_ms;
use protocol::ota::cmd;
use protocol::types::Ieee;
use zigbee::{CoreEvent, OtaFrame};

/// The server's side of a [`Session`].
struct Link {
    frames: mpsc::Sender<OtaFrame>,
    abort: CancellationToken,
    announce: Arc<Notify>,
}

pub(super) struct Server {
    worker: Worker,
    /// Checks done on request, from the workers
    checked: mpsc::Receiver<Ieee>,
    /// Devices with a check / update in progress; a session ends with its task
    sessions: HashMap<Ieee, Link>,
    /// zigbee2mqtt `lastChecked`: the last automatic or requested check of a device
    last_checked: HashMap<Ieee, i64>,
}

impl Server {
    pub(super) fn new(cx: ExtensionCx, data_dir: PathBuf) -> Self {
        let (checked_tx, checked) = mpsc::channel(16);
        Self {
            worker: Worker {
                cx,
                data_dir,
                checked: checked_tx,
            },
            checked,
            sessions: HashMap::new(),
            last_checked: HashMap::new(),
        }
    }

    fn cx(&self) -> &ExtensionCx {
        &self.worker.cx
    }

    pub(super) async fn run(mut self, mut events: Events, mut requests: mpsc::Receiver<Command>) {
        loop {
            tokio::select! {
                event = events.recv() => match event {
                    Some(Event::Core(CoreEvent::OtaCommand { ieee, frame })) => self.on_device_command(ieee, frame),
                    Some(Event::Core(CoreEvent::DeviceAnnounced { ieee, .. })) => self.on_announce(ieee),
                    Some(_) => {}
                    None => return,
                },
                Some(command) = requests.recv() => self.on_request(command),
                Some(ieee) = self.checked.recv() => {
                    self.last_checked.insert(ieee, now_ms());
                }
            }
        }
    }

    /// The live session of a device.
    fn session(&mut self, ieee: Ieee) -> Option<&Link> {
        if self
            .sessions
            .get(&ieee)
            .is_some_and(|l| l.frames.is_closed())
        {
            self.sessions.remove(&ieee);
        }
        self.sessions.get(&ieee)
    }

    /// Starts a session for a device that has none.
    fn start_session(&mut self, ieee: Ieee) -> Session {
        let (frames, rx) = mpsc::channel(FRAMES_QUEUED);
        let link = Link {
            frames,
            abort: CancellationToken::new(),
            announce: Arc::new(Notify::new()),
        };
        let session = Session {
            frames: rx,
            abort: link.abort.clone(),
            announce: link.announce.clone(),
        };
        self.sessions.insert(ieee, link);
        session
    }

    /// Every genOta command a device sends (client -> server).
    fn on_device_command(&mut self, ieee: Ieee, frame: OtaFrame) {
        if let Some(link) = self.session(ieee) {
            // the device repeats a request that gets no answer
            if let Err(mpsc::error::TrySendError::Full(_)) = link.frames.try_send(frame) {
                tracing::warn!("OTA of {ieee}: a request is dropped, the update falls behind");
            }
            return;
        }
        if frame.command == cmd::QUERY_NEXT_IMAGE_REQUEST {
            self.on_query(ieee, frame);
        }
    }

    /// A device announce: the end of an update.
    fn on_announce(&mut self, ieee: Ieee) {
        if let Some(link) = self.session(ieee) {
            link.announce.notify_waiters();
        }
    }

    /// A Query Next Image Request outside of a check / update (zigbee2mqtt `onZigbeeEvent`):
    /// a scheduled update, else maybe an automatic check; answered `NO_IMAGE_AVAILABLE`.
    fn on_query(&mut self, ieee: Ieee, frame: OtaFrame) {
        let Some(dev) = self.cx().device(ieee) else {
            return;
        };
        let Some(def) = self.cx().definition_for(&dev) else {
            return;
        };
        // a custom source overrides the definition's `ota`
        let scheduled =
            (dev.scheduled_ota.clone()).filter(|s| s.url.is_some() || def.ota.is_some());
        let answer = match scheduled {
            Some(source) => QueryAnswer::Scheduled(source),
            None if def.ota.is_some() && self.automatic_check_due(ieee) => {
                self.last_checked.insert(ieee, now_ms());
                QueryAnswer::Check
            }
            None => QueryAnswer::NoImage,
        };
        let session = self.start_session(ieee);
        let worker = self.worker.clone();
        self.cx().spawn(async move {
            if let Err(e) = worker
                .answer_device_query(ieee, frame, answer, session)
                .await
            {
                tracing::debug!("OTA query of {ieee}: {e:#}");
            }
        });
    }

    /// zigbee2mqtt `onZigbeeEvent`: a query starts a check unless automatic checks are disabled
    /// (`ota.disable_automatic_update_check`, also per device) or the last one is less than
    /// `ota.update_check_interval` minutes ago. The settings are read now.
    fn automatic_check_due(&self, ieee: Ieee) -> bool {
        let device_disabled =
            (self.cx().device_settings(ieee).options).get_bool("disable_automatic_update_check");
        let ota = &self.cx().settings().ota;
        if ota.disable_automatic_update_check || device_disabled.unwrap_or(false) {
            return false;
        }
        let interval_ms = ota.update_check_interval * 60_000.0;
        (self.last_checked.get(&ieee)).is_none_or(|t| (now_ms() - t) as f64 > interval_ms)
    }

    /// A request: what needs the sessions is decided here, the work runs as a task that
    /// replies.
    fn on_request(
        &mut self,
        Command {
            ieee,
            request,
            reply,
        }: Command,
    ) {
        let Some(dev) = self.cx().device(ieee) else {
            let _ = reply.send(Err(OtaError::DeviceNotFound));
            return;
        };
        let supports_ota = (self.cx().definition_for(&dev)).is_some_and(|d| d.ota.is_some());
        if let Some(link) = self.session(ieee) {
            let result = if matches!(request, OtaRequest::Abort) {
                link.abort.cancel();
                self.worker
                    .publish_update(ieee, UpdateState::Available, None, None);
                Ok(OtaReply::Aborted)
            } else {
                Err(OtaError::InProgress)
            };
            let _ = reply.send(result);
            return;
        }
        let worker = self.worker.clone();
        match request {
            OtaRequest::Check { url, downgrade } => {
                if url.is_none() && !supports_ota {
                    let _ = reply.send(Err(OtaError::NotSupported));
                    return;
                }
                let session = self.start_session(ieee);
                let source = Source { url, downgrade };
                self.cx().spawn(async move {
                    let _ = reply.send(worker.handle_check(ieee, &source, session).await);
                });
            }
            OtaRequest::Abort => {
                let _ = reply.send(Err(OtaError::NothingToAbort));
            }
            OtaRequest::Update {
                image,
                downgrade,
                transfer,
            } => {
                let session = self.start_session(ieee);
                self.cx().spawn(async move {
                    let result = worker
                        .handle_update(ieee, image, downgrade, supports_ota, &transfer, session)
                        .await;
                    let _ = reply.send(result);
                });
            }
            OtaRequest::Schedule { image, downgrade } => {
                self.cx().spawn(async move {
                    let result = worker.schedule(ieee, image, downgrade, supports_ota).await;
                    let _ = reply.send(result);
                });
            }
            OtaRequest::Unschedule => {
                self.cx().spawn(async move {
                    worker.unschedule(ieee).await;
                    let _ = reply.send(Ok(OtaReply::Unscheduled));
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::test_support::{controller_with, extension};

    /// A request while a device has a session: `update/abort` aborts it, anything else is
    /// refused; the device's genOta commands and announce go to the session, and once its task
    /// is gone the device is free again.
    #[tokio::test]
    async fn requests_and_frames_follow_the_session() {
        let ieee = Ieee(0x0015_8d00_0123_4567);
        let record = json!({"id": 2, "type": "Router", "ieeeAddr": ieee, "nwkAddr": 2,
            "epList": [1], "endpoints": {}, "interviewCompleted": true, "meta": {}});
        let c = controller_with(
            "ota-sessions",
            "homeassistant:\n  enabled: false\n",
            &[record],
        );
        let (cx, _events) = extension(&c, "test");
        let mut server = Server::new(cx, std::env::temp_dir());
        let request = |server: &mut Server, request| {
            let (reply, mut replied) = tokio::sync::oneshot::channel();
            server.on_request(Command {
                ieee,
                request,
                reply,
            });
            replied.try_recv().expect("answered right away")
        };
        let check = || OtaRequest::Check {
            url: None,
            downgrade: false,
        };

        let mut session = server.start_session(ieee);
        assert!(matches!(
            request(&mut server, check()),
            Err(OtaError::InProgress)
        ));
        let frame = OtaFrame {
            endpoint: 1,
            tsn: 7,
            command: cmd::IMAGE_BLOCK_REQUEST,
            payload: vec![],
        };
        server.on_device_command(ieee, frame);
        assert_eq!(session.frames.try_recv().map(|f| f.tsn).ok(), Some(7));
        {
            let announce = session.announce.clone();
            let announced = announce.notified();
            tokio::pin!(announced);
            announced.as_mut().enable();
            server.on_announce(ieee);
            assert!(futures::FutureExt::now_or_never(announced).is_some());
        }
        assert!(matches!(
            request(&mut server, OtaRequest::Abort),
            Ok(OtaReply::Aborted)
        ));
        assert!(session.abort.is_cancelled());

        drop(session);
        assert!(matches!(
            request(&mut server, OtaRequest::Abort),
            Err(OtaError::NothingToAbort)
        ));
        // free again: the device's definition has no OTA
        assert!(matches!(
            request(&mut server, check()),
            Err(OtaError::NotSupported)
        ));
    }

    /// zigbee2mqtt reads `ota.update_check_interval` on each query: a changed interval applies
    /// to the next one, and the schema doesn't mark it `requiresRestart`.
    #[tokio::test]
    async fn automatic_checks_follow_a_changed_interval() {
        // automatic checks are off by default here
        let yaml =
            "homeassistant:\n  enabled: false\nota:\n  disable_automatic_update_check: false\n";
        let c = controller_with("ota-interval", yaml, &[]);
        let (cx, _events) = extension(&c, "test");
        let mut server = Server::new(cx, std::env::temp_dir());
        let ieee = Ieee(0x0012_4b00_0000_0001);
        assert!(server.automatic_check_due(ieee), "never checked");
        server.last_checked.insert(ieee, now_ms() - 5 * 60_000);
        assert!(
            !server.automatic_check_due(ieee),
            "checked 5 minutes ago, every 1440 minutes"
        );
        let options = json!({"ota": {"update_check_interval": 1}});
        let restart = c.apply_options(options.as_object().unwrap()).await.unwrap();
        assert!(!restart);
        assert!(server.automatic_check_due(ieee));
        let options = json!({"ota": {"disable_automatic_update_check": true}});
        c.apply_options(options.as_object().unwrap()).await.unwrap();
        assert!(!server.automatic_check_due(ieee));
    }
}
