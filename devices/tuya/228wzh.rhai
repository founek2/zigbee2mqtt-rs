// Tuya 228WZH — Smoke detector with temperature and humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "228WZH").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_gyzlwu5q" },
    ],
    model: "228WZH",
    vendor: "Tuya",
    description: "Smoke detector with temperature and humidity sensor",

    exposes: [
        e::smoke(),
        e::temperature(),
        e::humidity(),
        e::enum_("battery_state", access::STATE, ["low", "medium", "high"]).with_description("State of the battery").with_category("diagnostic"),
        e::enum_("self_test", access::STATE, ["Checking", "Check success", "Check failure"]).with_description("Test button status"),
        e::enum_("silence", access::STATE_SET, ["ON"]).with_description("Silence alarm"),
        e::text("version", access::STATE_GET).with_description("Device version"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "smoke", "trueFalse0"],
            [9, "self_test", #{ lookup: #{ "checking": 0, "check_success": 1, "check_failure": 2 } }],
            [14, "battery_state", "batteryState"],
            [16, "silence", "onOff"],
            [23, "temperature", "divideBy10"],
            [24, "humidity", "raw"],
            [103, "version", "raw"],
        ]),
    ],
});
