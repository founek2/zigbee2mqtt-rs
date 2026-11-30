// KnockautX PIMS3028 — Cover plug-in receiver multi STAK 3/STAS 3
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "PIMS3028").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_eqpaxqdv" },
    ],
    model: "PIMS3028",
    vendor: "KnockautX",
    description: "Cover plug-in receiver multi STAK 3/STAS 3",

    exposes: [
        e::enum_("state", access::STATE_SET, ["open", "stop", "close", "lock", "unlock"]).with_description("Control commands"),
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::enum_("mode", access::STATE_SET, ["up", "up_delete", "remove_up_down"]).with_description("Set mode"),
        e::enum_("control_back", access::STATE_SET, ["forward", "back"]).with_description("Set the motor running direction"),
        e::binary("auto_power", access::STATE_SET, true, false).with_description("Add wireless remote"),
        e::enum_("work_state", access::STATE, ["opening", "closing", "123"]).with_description("Work state"),
        e::numeric("time_total", access::STATE).with_unit("s").with_description("Total travel time").with_value_min(0).with_value_max(600),
        e::enum_("situation_set", access::STATE, ["fully_open", "fully_close"]).with_description("Situation of the blinds"),
        e::binary("fault", access::STATE, true, false).with_description("Motor fault"),
        e::enum_("cover_limit", access::STATE_SET, ["set_up", "set_down", "delete_up", "delete_down", "delete_both"]).with_description("Set current position as the limit position").with_category("config"),
        e::numeric("favorite_position", access::STATE_SET).with_unit("%").with_description("Store the preferred cover position").with_category("config").with_value_min(0).with_value_max(100).with_value_step(1),
        e::numeric("angle_horizontal", access::STATE_SET).with_unit("°").with_description("Set the angle").with_value_min(0).with_value_max(100).with_value_step(25),
        e::enum_("calibration", access::STATE_SET, ["start", "end"]).with_description("Calibrate the travel limits"),
        e::numeric("quick_calibration", access::STATE_SET).with_unit("s").with_description("Set quick calibration").with_value_min(0).with_value_max(900),
        e::binary("switch", access::STATE_SET, true, false).with_description("Trigger best position"),
        e::enum_("reset", access::STATE_SET, ["reset"]).with_description("Trigger factory reset"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", #{ lookup: #{ "open": tuya::enum_(0), "stop": tuya::enum_(1), "close": tuya::enum_(2), "lock": tuya::enum_(3), "unlock": tuya::enum_(4) } }],
            [2, "position", "coverPosition"],
            [3, "position", "coverPositionInverted"],
            [4, "mode", #{ lookup: #{ "up": tuya::enum_(0), "up_delete": tuya::enum_(1), "remove_up_down": tuya::enum_(2) } }],
            [5, "control_back", #{ lookup: #{ "forward": tuya::enum_(0), "back": tuya::enum_(1) } }],
            [6, "auto_power", "raw"],
            [7, "work_state", #{ lookup: #{ "123": tuya::enum_(2), "opening": tuya::enum_(0), "closing": tuya::enum_(1) } }],
            [10, "time_total", "raw"],
            [11, "situation_set", #{ lookup: #{ "fully_open": tuya::enum_(0), "fully_close": tuya::enum_(1) } }],
            [12, "fault", "raw"],
            [16, "cover_limit", "coverLimit"],
            [19, "favorite_position", "raw"],
            [21, "angle_horizontal", "raw"],
            [101, "calibration", #{ lookup: #{ "start": tuya::enum_(0), "end": tuya::enum_(1) } }],
            [102, "quick_calibration", "raw"],
            [103, "switch", "raw"],
            [104, "reset", #{ lookup: #{ "reset": tuya::enum_(0) } }],
        ]),
    ],
});
