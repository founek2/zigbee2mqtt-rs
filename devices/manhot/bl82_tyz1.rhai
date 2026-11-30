// Manhot BL82-TYZ1 — Cover motor LPD
// Port of the zigbee-herdsman-converters definition (src/devices/manhot.ts, "BL82-TYZ1").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_7qc2wlqr" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_7qc2wlqr" },
    ],
    model: "BL82-TYZ1",
    vendor: "Manhot",
    description: "Cover motor LPD",

    exposes: [
        e::battery(),
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::enum_("motor_direction", access::STATE_SET, ["normal", "reversed"]).with_description("Motor rotation direction").with_category("config"),
        e::binary("auto_power", access::STATE_SET, "ON", "OFF").with_description("Manual pull, automatic run"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "coverAction"],
            [2, "position", "coverPosition"],
            [3, "position", "raw"],
            [5, "motor_direction", "tubularMotorDirection"],
            [13, "battery", "raw"],
            [6, "auto_power", "onOff"],
        ]),
    ],
});
