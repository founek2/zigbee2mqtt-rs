// Tuya YY-LT500 — Window opener
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "YY-LT500").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_a8z0g46u" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_a8z0g46u" },
    ],
    model: "YY-LT500",
    vendor: "Tuya",
    description: "Window opener",

    options: [
        e::binary("invert_cover", access::SET, true, false).with_description("Inverts the reported cover position and the state derived from it, false: open=100,close=0, true: open=0,close=100 (default false)."),
    ],

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [2, "state", "coverAction"],
            [7, "position", "coverPosition"],
            [8, "position", "coverPosition"],
        ]),
    ],
});
