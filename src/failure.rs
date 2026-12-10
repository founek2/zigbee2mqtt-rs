//! zigbee2mqtt's messages when it refuses or fails to start.

/// zigbee2mqtt `zigbee.ts` and `controller.ts` when zigbee-herdsman doesn't start (the adapter
/// failed to start); the error itself follows (`main`'s `Error: ..`).
pub(crate) const ADAPTER_START_FAILURE: [&str; 4] = [
    "Error while starting zigbee-herdsman",
    "Failed to start zigbee-herdsman",
    "Check https://www.zigbee2mqtt.io/guide/installation/20_zigbee2mqtt-fails-to-start_crashes-runtime.html for possible solutions",
    "Exiting...",
];

/// zigbee2mqtt `onboarding.ts` `onSettingsErrors` (written to stderr; without the failure web
/// page zigbee2mqtt starts after it).
#[must_use]
pub fn settings_errors(errors: &[String]) -> String {
    let mut text = String::from("\n\n!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!\n");
    text.push_str("            READ THIS CAREFULLY\n\n");
    text.push_str(
        "Refusing to start because configuration is not valid, found the following errors:\n",
    );
    for error in errors {
        text.push_str(&format!("- {error}\n"));
    }
    text.push_str(
        "\nIf you don't know how to solve this, read https://www.zigbee2mqtt.io/guide/configuration\n",
    );
    text.push_str("\n!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!\n\n\n");
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    /// zigbee2mqtt 2.14.3 `dist/util/onboarding.js` (each `console.error` ends its line)
    #[test]
    fn invalid_settings_are_listed_like_zigbee2mqtt() {
        let errors = [
            "advanced/last_seen must be equal to one of the allowed values".to_string(),
            "MQTT retention requires protocol version 5".to_string(),
        ];
        assert_eq!(
            settings_errors(&errors),
            "\n\n!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!\n\
             \x20           READ THIS CAREFULLY\n\n\
             Refusing to start because configuration is not valid, found the following errors:\n\
             - advanced/last_seen must be equal to one of the allowed values\n\
             - MQTT retention requires protocol version 5\n\
             \nIf you don't know how to solve this, read https://www.zigbee2mqtt.io/guide/configuration\n\
             \n!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!\n\n\n"
        );
    }
}
