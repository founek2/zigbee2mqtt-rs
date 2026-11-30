// Tuya TS0601_cover_9 — Cover motor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_cover_9").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_p2qzzazi" },
    ],
    model: "TS0601_cover_9",
    vendor: "Tuya",
    description: "Cover motor",

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::enum_("motor_direction", access::STATE_SET, ["normal", "reversed"]).with_description("Motor rotation direction").with_category("config"),
        e::battery(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "coverAction"],
            [2, "position", "coverPosition"],
            [3, "position", "raw"],
            [5, "motor_direction", "tubularMotorDirection"],
            [101, "battery", "raw"],
        ]),
    ],
});
