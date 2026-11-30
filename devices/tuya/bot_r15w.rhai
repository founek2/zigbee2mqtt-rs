// Tuya BOT-R15W — Beok wall thermostat (battery powered)
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "BOT-R15W").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_agcxaw3f" },
    ],
    model: "BOT-R15W",
    vendor: "Tuya",
    description: "Beok wall thermostat (battery powered)",

    exposes: [
        e::child_lock(),
        e::climate().with_system_mode(["off", "heat"], access::STATE_SET, "Mode of this device").with_preset(["manual", "auto", "mixed", "away"], "Mode of this device (similar to system_mode)").with_setpoint("current_heating_setpoint", 5, 35, 0.5, access::STATE_SET).with_running_state(["idle", "heat"], access::STATE, "The current running state").with_local_temperature(access::STATE, "Current temperature measured on the device").with_local_temperature_calibration(-9.9, 9.9, 0.1, access::STATE_SET),
        e::binary("frost_protection", access::STATE_SET, "ON", "OFF").with_description("Antifreeze function"),
        e::numeric("max_temperature_limit", access::STATE_SET).with_unit("°C").with_description("Maximum upper temperature").with_value_min(15).with_value_max(90).with_value_step(0.5).with_preset("default", 60, "Default value"),
        e::numeric("temperature_delta", access::STATE_SET).with_unit("°C").with_description("Delta between local temp and setpoint to trigger heat").with_value_min(0.5).with_value_max(10).with_value_step(0.5).with_preset("default", 1, "Default value"),
        e::binary("factory_reset", access::STATE_SET, "ON", "OFF").with_description("Full factory reset, use with caution!"),
        e::battery(),
    ],

    extend: [
        tuya::base(#{ time_start: "1970" }),
        tuya::datapoints([
            [1, "system_mode", #{ lookup: #{ "heat": true, "off": false } }],
            [2, "current_heating_setpoint", "divideBy10"],
            [3, "local_temperature", "divideBy10"],
            [4, "preset", #{ lookup: #{ "manual": tuya::enum_(0), "auto": tuya::enum_(1), "mixed": tuya::enum_(2), "away": tuya::enum_(3) } }],
            [9, "child_lock", "lockUnlock"],
            [15, "max_temperature_limit", "divideBy10"],
            [19, "local_temperature_calibration", "divideBy10"],
            [101, "running_state", #{ lookup: #{ "heat": tuya::enum_(1), "idle": tuya::enum_(0) } }],
            [102, "frost_protection", "onOff"],
            [103, "factory_reset", "onOff"],
            [107, "temperature_delta", "divideBy10"],
            [113, "battery", "raw"],
        ]),
    ],
});
