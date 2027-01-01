//! The two Zigbee exchanges of the extension, run outside its task: a ping (`pingQueue`) and
//! reading the state again after a reconnect (`retrieveState`).

use std::sync::Arc;
use std::time::Duration;

use crate::ExtensionCx;
use devices::Fields;
use model::database::DeviceRecord;
use protocol::types::Ieee;

/// zigbee2mqtt `RETRIEVE_ON_RECONNECT`: keys read after a reconnect, the later ones only when on.
const RETRIEVE_ON_RECONNECT: [(&[&str], bool); 3] = [
    (&["state"], false),
    (&["brightness"], true),
    (&["color", "color_temp"], true),
];

/// How a ping went.
pub(super) struct Pinged {
    pub(super) ieee: Ieee,
    pub(super) success: bool,
    /// The device was available when the ping started (it got two attempts)
    pub(super) available: bool,
}

/// `pingQueueExecuteNext` without the queue: two attempts 3 s apart for a device that was
/// available, one otherwise. Only the second attempt may recover (`ping(!available || i !==
/// 2)`).
pub(super) async fn ping(cx: ExtensionCx, dev: Arc<DeviceRecord>, available: bool) -> Pinged {
    let ieee = dev.ieee_addr;
    let name = cx.friendly_name(ieee);
    let attempts = if available { 2 } else { 1 };
    let mut success = false;
    for i in 1..=attempts {
        match cx.ping(ieee, !available || i != 2).await {
            Ok(()) => {
                success = true;
                tracing::debug!("Successfully pinged '{name}' (attempt {i}/{attempts})");
                break;
            }
            Err(e) => {
                tracing::warn!("Failed to ping '{name}' (attempt {i}/{attempts}, {e:#})");
                if i != attempts {
                    tokio::time::sleep(cx.pause(Duration::from_secs(3))).await;
                }
            }
        }
    }
    Pinged {
        ieee,
        success,
        available,
    }
}

/// `retrieveState`: reads state / brightness / color through the device's converters.
pub(super) async fn read_state(cx: ExtensionCx, ieee: Ieee) {
    let Some(dev) = cx.device(ieee) else { return };
    if cx.definition_for(&dev).is_none() {
        return;
    }
    let name = cx.friendly_name(ieee);
    tracing::debug!("Retrieving state of '{name}' after reconnect");
    for (keys, only_when_on) in RETRIEVE_ON_RECONNECT {
        if only_when_on && cx.state(ieee).get_str("state") != Some("ON") {
            continue;
        }
        let actions = match cx.get_actions(ieee, keys) {
            // herdsman pauses after an item no converter handles too
            Ok(actions) => actions.unwrap_or_default(),
            Err(e) => {
                tracing::error!("Failed to read state of '{name}' after reconnect ({e:#})");
                Vec::new()
            }
        };
        for a in &actions {
            if let Err(e) = cx.execute(ieee, a).await {
                tracing::error!("Failed to read state of '{name}' after reconnect ({e:#})");
                break;
            }
        }
        tokio::time::sleep(cx.pause(Duration::from_millis(500))).await;
    }
}
