// Tuya ZWT198/ZWT100-BH — Wall thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZWT198/ZWT100-BH").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_viy9ihs7" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_lzriup1j" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_xnbkhhdr" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_xnbkhhdr" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_oh8y8pv8" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_gops3slb" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_gops3slb" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_zjhoqbrd" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_zjhoqbrd" },
    ],
    model: "ZWT198/ZWT100-BH",
    vendor: "Tuya",
    description: "Wall thermostat",
    white_label: [
        #{ vendor: "AVATTO", model: "WT-100-BH", description: "Wall thermostat", fingerprint: [#{ manufacturer_name: "_TZE204_gops3slb" }, #{ manufacturer_name: "_TZE284_gops3slb" }] },
    ],

    exposes: [
        e::binary("factory_reset", access::STATE_SET, "ON", "OFF").with_description("Full factory reset, use with caution!"),
        e::child_lock(),
        e::enum_("sensor", access::STATE_SET, ["internal", "external", "both"]).with_description("Select temperature sensor to use").with_category("config"),
        e::climate().with_system_mode(["off", "heat"], access::STATE_SET, "Mode of this device").with_preset(["manual", "auto", "temporary_manual"], "Mode of this device (similar to system_mode)").with_setpoint("current_heating_setpoint", 5, 35, 0.5, access::STATE_SET).with_running_state(["idle", "heat"], access::STATE, "The current running state").with_local_temperature(access::STATE, "Current temperature measured on the device").with_local_temperature_calibration(-9.9, 9.9, 0.1, access::STATE_SET),
        e::binary("frost_protection", access::STATE_SET, "ON", "OFF").with_description("Antifreeze function"),
        e::numeric("max_temperature_limit", access::STATE_SET).with_unit("°C").with_description("Maximum upper temperature").with_value_min(15).with_value_max(90).with_value_step(0.5).with_preset("default", 60, "Default value"),
        e::numeric("deadzone_temperature", access::STATE_SET).with_unit("°C").with_description("The delta between local_temperature (5<t<35)and current_heating_setpoint to trigger Heat").with_value_min(0.1).with_value_max(10).with_value_step(0.1).with_preset("default", 1, "Default value"),
        e::enum_("backlight_mode", access::STATE_SET, ["off", "low", "medium", "high"]).with_description("Intensity of the backlight"),
        e::enum_("working_day", access::STATE_SET, ["disabled", "6-1", "5-2", "7"]).with_description("Workday setting"),
        e::text("schedule_weekday", access::STATE_SET).with_description("Workdays (6 times `hh:mm/cc.c°C`)"),
        e::text("schedule_holiday", access::STATE_SET).with_description("Holidays (2 times `hh:mm/cc.c°C)`"),
    ],

    extend: [
        tuya::base(#{ time_start: "1970" }),
        tuya::datapoints([
            [1, "system_mode", #{ lookup: #{ "heat": true, "off": false } }],
            [2, "current_heating_setpoint", "divideBy10"],
            [3, "local_temperature", "divideBy10"],
            [4, "preset", #{ lookup: #{ "auto": tuya::enum_(0), "manual": tuya::enum_(1), "temporary_manual": tuya::enum_(2) }, when: [#{ device: #{ manufacturer_name: ["_TZE204_lzriup1j", "_TZE204_gops3slb"] }, lookup: #{ "auto": tuya::enum_(1), "manual": tuya::enum_(0), "temporary_manual": tuya::enum_(2) } }] }],
            [9, "child_lock", "lockUnlock"],
            [11, "faultalarm", "raw"],
            [15, "max_temperature_limit", "divideBy10"],
            [19, "local_temperature_calibration", "divideBy10"],
            [101, "running_state", #{ lookup: #{ "heat": tuya::enum_(1), "idle": tuya::enum_(0) } }],
            [102, "frost_protection", "onOff"],
            [103, "factory_reset", "onOff"],
            [104, "working_day", #{ lookup: #{ "disabled": tuya::enum_(0), "6-1": tuya::enum_(2), "5-2": tuya::enum_(1), "7": tuya::enum_(3) }, when: [#{ device: #{ manufacturer_name: ["_TZE200_viy9ihs7"] }, lookup: #{ "disabled": tuya::enum_(0), "6-1": tuya::enum_(1), "5-2": tuya::enum_(2), "7": tuya::enum_(3) } }] }],
            [106, "sensor", #{ lookup: #{ "internal": tuya::enum_(0), "external": tuya::enum_(1), "both": tuya::enum_(2) } }],
            [107, "deadzone_temperature", "divideBy10"],
            [109, (), "ZWT198_schedule"],
            [109, "schedule_weekday", "ZWT198_schedule"],
            [109, "schedule_holiday", "ZWT198_schedule"],
            [110, "backlight_mode", "backlightModeOffLowMediumHigh"],
        ]),
    ],
});
