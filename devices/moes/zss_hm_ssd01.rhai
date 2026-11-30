// Moes ZSS-HM-SSD01 — Smoke sensor
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "ZSS-HM-SSD01").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_vawy74yh" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_vawy74yh" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_vawy74yh" },
    ],
    model: "ZSS-HM-SSD01",
    vendor: "Moes",
    description: "Smoke sensor",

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
