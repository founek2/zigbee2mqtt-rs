// QA QADZ2 — Dimmer 2 channel
// Port of the zigbee-herdsman-converters definition (src/devices/qa.ts, "QADZ2").

device(#{
    fingerprint: [
        #{ model_id: "TS110E", manufacturer_name: "_TZ3210_tkkb1ym8" },
    ],
    model: "QADZ2",
    vendor: "QA",
    description: "Dimmer 2 channel",
    multi_endpoint: true,

    exposes: [
        e::enum_("power_on_behavior", access::ALL, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
        e::enum_("switch_type", access::ALL, ["toggle", "state", "momentary"]).with_description("Type of the switch").with_category("config"),
    ],

    from_zigbee: [tuya::fz_power_on_behavior_1(), tuya::fz_ts110e_switch_type(), tuya::fz_ts110e(), fz::on_off()],
    to_zigbee: [tuya::tz_ts110e_light_onoff_brightness(), tuya::tz_power_on_behavior_1(), tuya::tz_ts110e_options()],

    extend: [
        tuya::magic_packet(),
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        light(#{ endpoint_names: ["l1", "l2"], power_on_behavior: false, configure_reporting: true, effect: false }),
    ],
});
