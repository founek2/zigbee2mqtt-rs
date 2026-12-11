// Moes ZHT-S03 — Zigbee wall thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "ZHT-S03").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_zxkwaztm" },
    ],
    model: "ZHT-S03",
    vendor: "Moes",
    description: "Zigbee wall thermostat",

    exposes: [
        e::child_lock(),
        e::climate().with_system_mode(["off", "heat"], access::STATE, "Mode of this device").with_setpoint("current_heating_setpoint", 5, 35, 0.5, access::STATE_SET).with_running_state(["idle", "heat"], access::STATE, "The current running state").with_preset(["schedule", "manual"], "Mode of this device (similar to system_mode)").with_local_temperature(access::STATE, "Current temperature measured on the device").with_local_temperature_calibration(-9.9, 9.9, 0.1, access::STATE_SET),
        e::numeric("temperature_delta", access::STATE_SET).with_unit("°C").with_description("The delta between local_temperature and current_heating_setpoint to trigger Heat").with_value_min(0.1).with_value_max(10).with_value_step(0.1).with_preset("default", 1, "Default value"),
        e::enum_("working_day", access::STATE_SET, ["mon_fri", "mon_sat", "mon_sun"]).with_description("Workday setting"),
        e::text("schedule_weekday", access::STATE_SET).with_description("Workdays (6 times `hh:mm/cc.c°C`)"),
        e::text("schedule_holiday", access::STATE_SET).with_description("Holidays (2 times `hh:mm/cc.c°C)`"),
        e::binary("frost_protection", access::STATE_SET, "ON", "OFF").with_description("Antifreeze function"),
    ],

    extend: [
        tuya::base(#{ time_start: "1970" }),
        tuya::datapoints([
            [36, "running_state", #{ lookup: #{ "cool": tuya::enum_(2), "heat": tuya::enum_(1), "idle": tuya::enum_(0) } }],
            [1, "system_mode", #{ lookup: #{ "heat": true, "off": false } }],
            [2, "preset", #{ lookup: #{ "schedule": tuya::enum_(0), "manual": tuya::enum_(1) } }],
            [10, "frost_protection", "onOff"],
            [16, "current_heating_setpoint", "divideBy10"],
            [24, "local_temperature", "divideBy10"],
            [40, "child_lock", "lockUnlock"],
            [109, "local_temperature_calibration", "divideBy10"],
            [112, "temperature_delta", "divideBy10"],
            [31, "working_day", #{ lookup: #{ "mon_fri": tuya::enum_(0), "mon_sat": tuya::enum_(1), "mon_sun": tuya::enum_(2) } }],
            [67, (), "ZWT198_schedule"],
            [67, "schedule_weekday", "ZWT198_schedule"],
            [68, "schedule_holiday", "ZWT198_schedule"],
        ]),
    ],
});
