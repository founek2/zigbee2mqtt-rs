// HOBEIAN ZG-204ZL — Luminance motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-204ZL").

device(#{
    zigbee_model: ["ZG-204ZL"],
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_3towulqd" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_1ibpyhdc" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_bh3n6gk8" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ttcovulf" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_gjldowol" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_s6hzw8g2" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_jxyhl4eq" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_qxyh4r7g" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_na5qlzow" },
    ],
    model: "ZG-204ZL",
    vendor: "HOBEIAN",
    description: "Luminance motion sensor",
    white_label: [
        #{ vendor: "Nedis", model: "ZBSM20WT", description: "Nedis motion sensor", fingerprint: [#{ manufacturer_name: "_TZE200_s6hzw8g2" }] },
    ],

    exposes: [
        e::occupancy(),
        e::illuminance(),
        e::battery(),
        e::enum_("sensitivity", access::STATE_SET, ["low", "medium", "high"]).with_description("PIR sensor sensitivity (refresh and update only while active)"),
        e::enum_("keep_time", access::STATE_SET, ["10", "30", "60", "120"]).with_description("PIR keep time in seconds (refresh and update only while active)"),
        e::numeric("illuminance_interval", access::STATE_SET).with_unit("minutes").with_description("Brightness acquisition interval (refresh and update only while active)").with_value_min(1).with_value_max(720).with_value_step(1),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "occupancy", "trueFalse0"],
            [4, "battery", "raw"],
            [9, "sensitivity", #{ lookup: #{ "low": tuya::enum_(0), "medium": tuya::enum_(1), "high": tuya::enum_(2) } }],
            [10, "keep_time", #{ lookup: #{ "10": tuya::enum_(0), "30": tuya::enum_(1), "60": tuya::enum_(2), "120": tuya::enum_(3) } }],
            [12, "illuminance", "raw"],
            [101, "illuminance", "raw"],
            [102, "illuminance_interval", "raw"],
        ]),
    ],
});
