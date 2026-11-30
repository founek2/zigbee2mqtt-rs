// Moes ZS-SF-EUC-WH-MS — Star feather Zigbee curtain switch
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "ZS-SF-EUC-WH-MS").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_upt8lzi0" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_i8sdouy0" },
    ],
    model: "ZS-SF-EUC-WH-MS",
    vendor: "Moes",
    description: "Star feather Zigbee curtain switch",

    options: [
        e::binary("invert_cover", access::SET, true, false).with_description("Inverts the reported cover position and the state derived from it, false: open=100,close=0, true: open=0,close=100 (default false)."),
    ],

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::enum_("calibration", access::STATE_SET, ["start", "end"]).with_description("Calibration mode"),
        e::binary("backlight_switch", access::STATE_SET, "ON", "OFF").with_description("Enable or disable button backlight"),
        e::enum_("motor_direction", access::STATE_SET, ["normal", "reversed"]).with_description("Motor rotation direction").with_category("config"),
        e::numeric("motor_working_time", access::STATE_SET).with_unit("s").with_description("Full travel time of the motor (10-180s)").with_value_min(10).with_value_max(180),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "coverAction"],
            [2, "position", "coverPosition"],
            [3, "calibration", #{ lookup: #{ "start": tuya::enum_(0), "end": tuya::enum_(1) } }],
            [7, "backlight_switch", "onOff"],
            [8, "motor_direction", "tubularMotorDirection"],
            [10, "motor_working_time", "raw"],
        ]),
    ],
});
