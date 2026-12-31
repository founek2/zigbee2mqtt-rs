//! The definition's `override_ha_discovery_payload` (herdsman `meta.overrideHaDiscoveryPayload`),
//! applied as zigbee2mqtt's `discover` does: after the topics are filled in, before the user's
//! `homeassistant` options. The hook's values are those of neo.ts (NAS-AB06B2).

use super::*;

const SIREN: &str = "0x00158d00000007cd";

#[tokio::test]
async fn the_definition_changes_its_payloads_before_the_user() {
    let mut s = setup(
        "ha-hook",
        &format!(
            "homeassistant:\n  enabled: true\nmqtt:\n  enabled: false\ndevices:\n  '{SIREN}':\n    friendly_name: siren\n    homeassistant:\n      switch_alarm_switch:\n        payload_off: 'NO'\n"
        ),
        &[record(SIREN, "TS0601", "_TZE200_nlrfgpny")],
    );
    s.spawn();
    wait().await;
    let published = s.external();
    let switch = find(
        &published,
        &format!("homeassistant/switch/{SIREN}/switch_alarm_switch/config"),
    )
    .expect("alarm switch discovered");
    // the definition's
    assert_eq!(switch["command_template"], "{{ value }}");
    assert_eq!(
        switch["state_value_template"],
        "{{ value_json.alarm_switch | default('') }}"
    );
    assert!(switch.get("value_template").is_none());
    assert_eq!(switch["payload_on"], "ON");
    assert_eq!(switch["support_duration"], false);
    // after the topics are filled in, then the user's options win
    assert_eq!(
        switch["command_topic"],
        "zigbee2mqtt/siren/set/alarm_switch"
    );
    assert_eq!(switch["payload_off"], "NO");

    // other entities of the device are left alone
    let tamper = find(
        &published,
        &format!("homeassistant/switch/{SIREN}/switch_tamper_alarm_switch/config"),
    )
    .expect("tamper switch discovered");
    assert!(tamper.get("command_template").is_none());
}
