// Tuya ZY-M100-S_3 — Human presence detector
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZY-M100-S_3").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_nbkshs6k" },
    ],
    model: "ZY-M100-S_3",
    vendor: "Tuya",
    description: "Human presence detector",

    exposes: [
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::illuminance(),
        e::enum_("sensitivity", access::STATE_SET, ["low", "medium", "high"]).with_description("PIR sensor sensitivity (refresh and update only while active)"),
        e::enum_("keep_time", access::STATE_SET, ["30", "60", "120"]).with_description("PIR keep time in seconds (refresh and update only while active)"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "presence", #{ lookup: #{ "True": 0, "False": 1 } }],
            [9, "sensitivity", #{ lookup: #{ "low": tuya::enum_(0), "medium": tuya::enum_(1), "high": tuya::enum_(2) } }],
            [10, "keep_time", #{ lookup: #{ "30": tuya::enum_(0), "60": tuya::enum_(1), "120": tuya::enum_(2) } }],
            [12, "illuminance", "raw"],
        ]),
    ],
});
