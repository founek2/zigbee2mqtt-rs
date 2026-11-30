// RINNconnect WSER40 — Roller Controller
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "WSER40").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_pk0sfzvr" },
    ],
    model: "WSER40",
    vendor: "RINNconnect",
    description: "Roller Controller",

    options: [
        e::binary("invert_cover", access::SET, true, false).with_description("Inverts the reported cover position and the state derived from it, false: open=100,close=0, true: open=0,close=100 (default false)."),
    ],

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", #{ lookup: #{ "OPEN": tuya::enum_(0), "CLOSE": tuya::enum_(1), "STOP": tuya::enum_(2) } }],
            [102, "position", "coverPosition"],
            [103, "position", "coverPosition"],
        ]),
    ],
});
