//! `bridge/request/device/ota_update/{check,update,schedule,unschedule}[/downgrade|/abort]`
//! (zigbee2mqtt `otaUpdate`): the request is parsed here, the work is the OTA extension's.

use serde::Serialize;
use serde_json::Value as Json;

use super::Result;
use super::device::Id;
use super::payload::parse_or;
use super::router::to_json;
use crate::app::ota::{ImageSource, OtaError, OtaReply, OtaRequest, Transfer};
use crate::devices::Fields;
use crate::z2m::Bridge;
use crate::z2m::error::ApiError;

impl Bridge {
    /// `kind` is the request below `bridge/request/device/ota_update/`, the device is `id`.
    pub(super) async fn ota_update_request(&self, kind: &str, p: &Json) -> Result<Json> {
        let Id { id } = parse_or(p, "id")?;
        let id = id.as_str().trim();
        let ieee = self.device_by_name(id)?;
        let reply = match ota_request(kind, p) {
            Ok(request) => self.ota.request(ieee, request).await,
            Err(e) => Err(e),
        };
        let reply = reply.map_err(|e| ApiError::ota(e, id, self.app.friendly_name(ieee)))?;
        to_json(&ota_response(id, reply))
    }
}

/// The request `<kind>[/<modifier>]` below `device/ota_update/`.
fn ota_request(kind: &str, p: &Json) -> std::result::Result<OtaRequest, OtaError> {
    let mut parts = kind.split('/');
    let kind = parts.next().unwrap_or_default();
    let modifier = parts.next();
    let downgrade = modifier == Some("downgrade");
    Ok(match kind {
        "check" => OtaRequest::Check {
            url: p.defined("url").and_then(Json::as_str).map(String::from),
            downgrade,
        },
        "update" if modifier == Some("abort") => OtaRequest::Abort,
        "update" => OtaRequest::Update {
            image: image_source(p),
            downgrade,
            transfer: Transfer {
                image_block_request_timeout: number(p, "image_block_request_timeout"),
                image_block_response_delay: number(p, "image_block_response_delay"),
                default_maximum_data_size: number(p, "default_maximum_data_size"),
            },
        },
        "schedule" => OtaRequest::Schedule {
            image: image_source(p),
            downgrade,
        },
        "unschedule" => OtaRequest::Unschedule,
        other => return Err(OtaError::UnknownRequest(other.into())),
    })
}

/// An uploaded image (`hex: {data, file_name}`), else `url`, else the index.
fn image_source(p: &Json) -> ImageSource {
    if let Some(hex) = p.defined("hex") {
        return ImageSource::Upload {
            data: hex.get_str("data").map(String::from),
            file_name: hex.get_str("file_name").map(String::from),
        };
    }
    match p.defined("url").and_then(Json::as_str) {
        Some(url) => ImageSource::Url(url.into()),
        None => ImageSource::Index,
    }
}

fn number(p: &Json, key: &str) -> Option<u64> {
    p.defined(key).and_then(Json::as_u64)
}

/// A request through the parsing and response of the bridge, for tests of the extension.
#[cfg(test)]
pub(super) async fn ota_test_request(
    ota: &crate::app::ota::OtaHandle,
    ieee: protocol::types::Ieee,
    name: &str,
    p: &Json,
) -> std::result::Result<Json, OtaError> {
    let reply = ota
        .request(
            ieee,
            ota_request(name.trim_start_matches("device/ota_update/"), p)?,
        )
        .await?;
    let response = ota_response(&ieee.to_string(), reply);
    Ok(serde_json::to_value(response).expect("an OTA response serializes"))
}

/// The OTA responses (zigbee2mqtt `otaUpdate`); `source` and `release_notes` are `null` when
/// unknown.
#[derive(Serialize)]
#[serde(untagged)]
enum OtaResponse {
    Checked {
        id: String,
        update_available: bool,
        downgrade: bool,
        source: Option<String>,
        release_notes: Option<String>,
    },
    Updated {
        id: String,
        from: Json,
        to: Json,
    },
    Scheduled {
        id: String,
        url: String,
    },
    Done {
        id: String,
    },
}

fn ota_response(id: &str, reply: OtaReply) -> OtaResponse {
    let id = id.to_string();
    match reply {
        OtaReply::Checked {
            available,
            downgrade,
            source,
            release_notes,
        } => OtaResponse::Checked {
            id,
            update_available: available,
            downgrade,
            source,
            release_notes,
        },
        OtaReply::Updated { from, to } => OtaResponse::Updated { id, from, to },
        OtaReply::Scheduled { url: Some(url) } => OtaResponse::Scheduled { id, url },
        OtaReply::Aborted | OtaReply::Scheduled { url: None } | OtaReply::Unscheduled => {
            OtaResponse::Done { id }
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn ota_response(id: &str, reply: OtaReply) -> Json {
        serde_json::to_value(super::ota_response(id, reply)).unwrap()
    }

    #[test]
    fn requests_are_parsed_like_zigbee2mqtt() {
        let p = json!({"id": "plug", "url": "https://x/index.json"});
        assert!(matches!(
            ota_request("check/downgrade", &p),
            Ok(OtaRequest::Check { url: Some(u), downgrade: true }) if u == "https://x/index.json"
        ));
        let p = json!({"id": "plug", "hex": {"file_name": "a.ota"}, "url": "ignored",
                       "image_block_response_delay": 50, "default_maximum_data_size": 0});
        let Ok(OtaRequest::Update {
            image: ImageSource::Upload { data, file_name },
            downgrade: false,
            transfer,
        }) = ota_request("update", &p)
        else {
            panic!("an update of an upload");
        };
        assert_eq!((data, file_name.as_deref()), (None, Some("a.ota")));
        assert_eq!(transfer.image_block_response_delay, Some(50));
        assert_eq!(transfer.default_maximum_data_size, Some(0));
        assert!(matches!(
            ota_request("update/abort", &p),
            Ok(OtaRequest::Abort)
        ));
        assert!(matches!(
            ota_request("schedule", &json!({"id": "plug"})),
            Ok(OtaRequest::Schedule {
                image: ImageSource::Index,
                downgrade: false
            })
        ));
        assert!(matches!(
            ota_request("nope", &p),
            Err(OtaError::UnknownRequest(k)) if k == "nope"
        ));
    }

    #[test]
    fn responses_like_zigbee2mqtt() {
        let checked = OtaReply::Checked {
            available: true,
            downgrade: false,
            source: Some("https://x/a.ota".into()),
            release_notes: None,
        };
        assert_eq!(
            ota_response("plug", checked),
            json!({"id": "plug", "update_available": true, "downgrade": false,
                   "source": "https://x/a.ota", "release_notes": null})
        );
        let scheduled = OtaReply::Scheduled {
            url: Some("/data/ota/a.ota".into()),
        };
        assert_eq!(
            ota_response("plug", scheduled),
            json!({"id": "plug", "url": "/data/ota/a.ota"})
        );
        assert_eq!(
            ota_response("plug", OtaReply::Unscheduled),
            json!({"id": "plug"})
        );
    }
}
