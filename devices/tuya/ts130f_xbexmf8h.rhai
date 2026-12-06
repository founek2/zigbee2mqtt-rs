// Tuya TS130F_xbexmf8h — Blind/curtain motor controller
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS130F_xbexmf8h").

device(#{
    fingerprint: [
        #{ model_id: "TS130F", manufacturer_name: "_TZE20C_xbexmf8h" },
    ],
    model: "TS130F_xbexmf8h",
    vendor: "Tuya",
    description: "Blind/curtain motor controller",

    exposes: [
        e::cover().with_position(),
        e::numeric("calibration_time", access::STATE).with_unit("s").with_description("Calibration time measured by motor").with_category("diagnostic").with_value_step(0.1),
        e::enum_("motor_direction", access::STATE_SET, ["normal", "reversed"]).with_description("Motor rotation direction").with_category("config"),
        e::binary("calibration", access::STATE_SET, "ON", "OFF").with_description("Calibration mode").with_category("config"),
        e::enum_("switch_type", access::STATE_SET, ["momentary", "toggle"]).with_description("Type of the installed switch").with_category("config"),
        e::binary("backlight_mode", access::STATE_SET, "ON", "OFF").with_description("Switch backlight").with_category("config"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "coverAction"],
            [2, "position", "coverPosition"],
            [3, "calibration", "onOffEnumOn0"],
            [8, "motor_direction", "tubularMotorDirection"],
            [10, "calibration_time", #{ from: #{ divide_by: 10 } }],
            [12, "switch_type", #{ lookup: #{ "momentary": tuya::enum_(0), "toggle": tuya::enum_(1) } }],
            [14, "backlight_mode", "onOffEnumOn0"],
        ]),
    ],
});
