// Xenon Smart X7726 — Smart Zigbee curtain motor
// Port of the zigbee-herdsman-converters definition (src/devices/xenon.ts, "X7726").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_hbjwgkdh" },
    ],
    model: "X7726",
    vendor: "Xenon Smart",
    description: "Smart Zigbee curtain motor",

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::enum_("calibration", access::STATE_SET, ["start", "finish"]),
        e::temperature(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "coverAction"],
            [2, "position", "coverPosition"],
            [3, "position", "coverPosition"],
            [102, "calibration", #{ lookup: #{ "start": tuya::enum_(0), "finish": tuya::enum_(1) } }],
            [103, "temperature", "raw"],
        ]),
    ],
});
