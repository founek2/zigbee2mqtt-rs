// SODA S8 — S8 premium window handle
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "S8").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_j7sgd8po" },
    ],
    model: "S8",
    vendor: "SODA",
    description: "S8 premium window handle",

    exposes: [
        e::battery(),
        e::battery_low(),
        e::binary("vacation", access::STATE_SET, "ON", "OFF").with_description("Vacation mode"),
        e::enum_("alarm", access::STATE, ["ALARM", "IDLE"]).with_description("Alarm"),
        e::binary("alarm_switch", access::STATE_SET, "ON", "OFF").with_description("Alarm enable"),
        e::binary("handlesound", access::STATE_SET, "ON", "OFF").with_description("Handle closed sound"),
        e::enum_("opening_mode", access::STATE, ["closed", "tilted"]).with_description("Window tilt"),
        e::temperature(),
        e::humidity(),
        e::binary("keysound", access::STATE_SET, "ON", "OFF").with_description("Key beep sound"),
        e::enum_("sensitivity", access::STATE_SET, ["off", "low", "medium", "high", "max"]).with_description("Sensitivity of the alarm sensor"),
        e::enum_("position", access::STATE, ["up", "right", "down", "left"]),
        e::enum_("button_left", access::STATE, ["released", "pressed"]),
        e::enum_("button_right", access::STATE, ["released", "pressed"]),
        e::numeric("duration", access::STATE_SET).with_unit("sec").with_description("Duration of the alarm").with_value_min(0).with_value_max(300).with_value_step(1).with_preset("default", 180, "Default value"),
        e::numeric("update_frequency", access::STATE_SET).with_unit("min").with_description("Update frequency").with_value_min(0).with_value_max(700).with_preset("default", 20, "Default value"),
        e::enum_("calibrate", access::STATE_SET, ["clear", "execute"]),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [3, "battery", "raw"],
            [8, "temperature", "divideBy10"],
            [101, "humidity", "raw"],
            [102, "alarm", #{ lookup: #{ "IDLE": tuya::enum_(0), "ALARM": tuya::enum_(1) } }],
            [103, "opening_mode", #{ lookup: #{ "closed": tuya::enum_(0), "tilted": tuya::enum_(1) } }],
            [104, "position", #{ lookup: #{ "left": tuya::enum_(4), "up": tuya::enum_(1), "down": tuya::enum_(2), "right": tuya::enum_(3) } }],
            [105, "button_left", #{ lookup: #{ "released": tuya::enum_(0), "pressed": tuya::enum_(1) } }],
            [106, "button_right", #{ lookup: #{ "released": tuya::enum_(0), "pressed": tuya::enum_(1) } }],
            [107, "vacation", #{ lookup: #{ "OFF": tuya::enum_(0), "ON": tuya::enum_(1) } }],
            [108, "sensitivity", #{ lookup: #{ "off": tuya::enum_(0), "low": tuya::enum_(1), "medium": tuya::enum_(2), "high": tuya::enum_(3), "max": tuya::enum_(4) } }],
            [109, "alarm_switch", #{ lookup: #{ "OFF": tuya::enum_(0), "ON": tuya::enum_(1) } }],
            [110, "update_frequency", "raw"],
            [111, "keysound", #{ lookup: #{ "OFF": tuya::enum_(0), "ON": tuya::enum_(1) } }],
            [112, "battery_low", "trueFalse0"],
            [113, "duration", "raw"],
            [114, "handlesound", #{ lookup: #{ "OFF": tuya::enum_(0), "ON": tuya::enum_(1) } }],
            [120, "calibrate", #{ lookup: #{ "clear": tuya::enum_(0), "execute": tuya::enum_(1) } }],
        ]),
    ],
});
