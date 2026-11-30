// Heiman HS2SA-1 — Photoelectric Smoke Alarm
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "HS2SA-1").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_ai4rqhky" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_ai4rqhky" },
    ],
    model: "HS2SA-1",
    vendor: "Heiman",
    description: "Photoelectric Smoke Alarm",

    exposes: [
        e::smoke(),
        e::battery(),
        e::enum_("battery_state", access::STATE, ["low", "medium", "high"]).with_description("State of the battery").with_category("diagnostic"),
        e::binary("silence", access::STATE_SET, "ON", "OFF"),
        e::enum_("self_test", access::STATE, ["checking", "check_success", "check_failure"]),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "smoke", "trueFalse0"],
            [9, "self_test", #{ lookup: #{ "checking": 0, "check_success": 1, "check_failure": 2 } }],
            [14, "battery_state", "batteryState"],
            [15, "battery", "raw"],
            [16, "silence", "onOff"],
        ]),
    ],
});
