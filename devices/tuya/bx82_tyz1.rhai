// Manhot BX82-TYZ1 — Cover motor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "BX82-TYZ1").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_2rvvqjoa" },
    ],
    model: "BX82-TYZ1",
    vendor: "Manhot",
    description: "Cover motor",

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::enum_("motor_direction", access::STATE_SET, ["normal", "reversed"]).with_description("Motor rotation direction").with_category("config"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", #{ lookup: #{ "OPEN": tuya::enum_(2), "STOP": tuya::enum_(1), "CLOSE": tuya::enum_(0) } }],
            [2, "position", "coverPosition"],
            [3, "position", "raw"],
            [5, "motor_direction", "tubularMotorDirection"],
        ]),
    ],
});
