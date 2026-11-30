// Tuya TS0301_cover_1 — Cover motor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0301_cover_1").

device(#{
    fingerprint: [
        #{ model_id: "TS0301", manufacturer_name: "_TZE210_m6lwazh9" },
    ],
    model: "TS0301_cover_1",
    vendor: "Tuya",
    description: "Cover motor",

    options: [
        e::binary("invert_cover", access::SET, true, false).with_description("Inverts the reported cover position and the state derived from it, false: open=100,close=0, true: open=0,close=100 (default false)."),
    ],

    exposes: [
        e::battery(),
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::enum_("reverse_direction", access::STATE_SET, ["forward", "back"]).with_description("Reverse the motor direction"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "coverAction"],
            [2, "position", "coverPosition"],
            [3, "position", "coverPosition"],
            [5, "reverse_direction", #{ lookup: #{ "forward": tuya::enum_(0), "back": tuya::enum_(1) } }],
            [13, "battery", "raw"],
        ]),
    ],
});
