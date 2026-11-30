// Tuya Y1_IN — Smart human presence sensor 24G
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "Y1_IN").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_bmdsp6bs" },
    ],
    model: "Y1_IN",
    vendor: "Tuya",
    description: "Smart human presence sensor 24G",

    exposes: [
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::illuminance(),
        e::numeric("keep_sensitivity", access::STATE_SET).with_description("Keep sensitivity").with_value_min(0).with_value_max(10).with_value_step(1),
        e::numeric("trigger_sensitivity", access::STATE_SET).with_description("Trigger sensitivity").with_value_min(1).with_value_max(20).with_value_step(1),
        e::numeric("fading_time", access::STATE_SET).with_unit("s").with_description("Presence timeout").with_value_min(1).with_value_max(60).with_value_step(1),
        e::numeric("target_distance", access::STATE).with_unit("m").with_description("Distance to target"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "presence", "trueFalse1"],
            [102, "fading_time", "raw"],
            [103, "illuminance", "raw"],
            [110, "keep_sensitivity", "raw"],
            [114, "trigger_sensitivity", "raw"],
            [182, "target_distance", "divideBy10"],
            [183, (), ()],
        ]),
    ],
});
