// Heat Decor HD-T1000 — Floor thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "HD-T1000").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_spyvfeti" },
    ],
    model: "HD-T1000",
    vendor: "Heat Decor",
    description: "Floor thermostat",

    exposes: [
        e::climate().with_system_mode(["off", "heat"], access::STATE_SET, "Mode of this device").with_running_state(["idle", "heat"], access::STATE, "The current running state").with_local_temperature(access::STATE, "Current temperature measured on the device").with_local_temperature_calibration(-9, 9, 1, access::STATE_SET).with_setpoint("current_heating_setpoint", 5, 35, 0.5, access::STATE_SET),
        e::enum_("work_mode", access::STATE_SET, ["manual", "schedule"]),
        e::binary("child_lock", access::STATE_SET, true, false),
        e::binary("frost_protection", access::STATE_SET, true, false),
        e::binary("window_detection", access::STATE_SET, true, false),
        e::numeric("max_air_temperature", access::STATE_SET).with_unit("°C").with_value_min(35).with_value_max(95).with_value_step(0.5),
        e::numeric("max_floor_temperature", access::STATE_SET).with_unit("°C").with_value_min(5).with_value_max(60).with_value_step(0.5),
        e::numeric("deadzone_temperature", access::STATE_SET).with_unit("°C").with_value_min(0.5).with_value_max(5).with_value_step(0.5),
        e::numeric("window_detection_time", access::STATE_SET).with_unit("min").with_value_min(2).with_value_max(30).with_value_step(1),
        e::numeric("window_detection_temperature", access::STATE_SET).with_unit("°C").with_value_min(2).with_value_max(4).with_value_step(1),
        e::numeric("window_detection_recovery_time", access::STATE_SET).with_unit("min").with_value_min(10).with_value_max(60).with_value_step(1),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "system_mode", #{ lookup: #{ "heat": true, "off": false } }],
            [2, "work_mode", #{ lookup: #{ "manual": tuya::enum_(0), "schedule": tuya::enum_(1) } }],
            [3, "running_state", #{ lookup: #{ "heat": 0, "idle": 1 } }],
            [10, "frost_protection", "raw"],
            [8, "window_detection", "raw"],
            [16, "current_heating_setpoint", "divideBy10"],
            [19, "max_air_temperature", "divideBy10"],
            [24, "local_temperature", "divideBy10"],
            [27, "local_temperature_calibration", "raw"],
            [40, "child_lock", "raw"],
            [101, "max_floor_temperature", "divideBy10"],
            [102, "deadzone_temperature", "divideBy10"],
            [104, "window_detection_time", "raw"],
            [105, "window_detection_temperature", "raw"],
            [106, "window_detection_recovery_time", "raw"],
        ]),
    ],
});
