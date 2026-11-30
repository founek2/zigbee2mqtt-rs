// Senoro Senoro.Win v2 — Window sensor with 3-state opening (DP101), optional alarm, battery
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "Senoro.Win v2").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_6teua268" },
    ],
    model: "Senoro.Win v2",
    vendor: "Senoro",
    description: "Window sensor with 3-state opening (DP101), optional alarm, battery",

    exposes: [
        e::enum_("opening_state", access::STATE, ["open", "closed", "tilted"]).with_description("Opening state"),
        e::binary("alarm_state", access::STATE_SET, true, false).with_description("Alarm state"),
        e::binary("setup_mode", access::STATE_SET, true, false).with_description("Exit Setup Mode"),
        e::binary("alarm_siren", access::STATE_SET, true, false).with_description("Alarm siren"),
        e::numeric("alarm_siren_duration", access::STATE_SET).with_description("Alarm siren duration").with_value_min(5).with_value_max(180).with_value_step(1),
        e::numeric("vibration", access::STATE).with_description("Value of vibration."),
        e::numeric("vibration_limit", access::STATE_SET).with_description("Vibration limit").with_value_min(0).with_value_max(100).with_value_step(1),
        e::binary("vibration_siren", access::STATE_SET, true, false).with_description("Vibration siren"),
        e::numeric("vibration_siren_duration", access::STATE_SET).with_description("Vibration siren duration").with_value_min(5).with_value_max(180).with_value_step(1),
        e::binary("close_signal", access::STATE_SET, true, false).with_description("Close signal"),
        e::numeric("transmission_power", access::STATE_SET).with_description("Transmission power").with_value_min(11).with_value_max(19).with_value_step(1),
        e::binary("magnetic_status", access::STATE, true, false).with_description("Magnetic status"),
        e::battery(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [101, "opening_state", #{ lookup: #{ "open": 0, "closed": 1, "tilted": 2 } }],
            [16, "alarm_state", "raw"],
            [107, "setup_mode", "raw"],
            [103, "alarm_siren", "raw"],
            [109, "alarm_siren_duration", "raw"],
            [102, "vibration", "raw"],
            [106, "vibration_limit", "raw"],
            [110, "vibration_siren_duration", "raw"],
            [108, "vibration_siren", "raw"],
            [104, "close_signal", "raw"],
            [105, "transmission_power", "raw"],
            [111, "magnetic_status", "raw"],
            [2, "battery", "raw"],
        ]),
    ],
});
