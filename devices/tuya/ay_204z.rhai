// AOYAN AY-204Z — PIR motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "AY-204Z").

device(#{
    fingerprint: [
        #{ model_id: "AY-204Z", manufacturer_name: "AOYAN" },
        #{ model_id: "AY-204Z", manufacturer_name: "AOYAN " },
        #{ model_id: "AY-204Z", manufacturer_name: "AOYAN  " },
    ],
    model: "AY-204Z",
    vendor: "AOYAN",
    description: "PIR motion sensor",

    exposes: [
        e::enum_("sensitivity", access::STATE_SET, ["low", "medium", "high"]).with_description("PIR sensor sensitivity (refresh and update only while active)"),
        e::enum_("keep_time", access::STATE_SET, ["10", "30", "60", "120"]).with_description("PIR keep time in seconds (refresh and update only while active)"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [9, "sensitivity", #{ lookup: #{ "low": tuya::enum_(0), "medium": tuya::enum_(1), "high": tuya::enum_(2) } }],
            [10, "keep_time", #{ lookup: #{ "10": tuya::enum_(0), "30": tuya::enum_(1), "60": tuya::enum_(2), "120": tuya::enum_(3) } }],
        ]),
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
        battery(),
    ],
});
