// Tuya TE-1Z — Floor heating thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TE-1Z").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_khah2lkr" },
    ],
    model: "TE-1Z",
    vendor: "Tuya",
    description: "Floor heating thermostat",

    exposes: [
        e::binary("state", access::STATE_SET, "ON", "OFF").with_description("Turn system on or standby mode"),
        e::climate().with_setpoint("current_heating_setpoint", 5, 35, 0.5, access::STATE_SET).with_running_state(["idle", "heat"], access::STATE, "The current running state").with_preset(["auto", "manual", "mixed"], "Mode of this device (similar to system_mode)").with_local_temperature_calibration(-9, 9, 1, access::STATE_SET).with_local_temperature(access::STATE, "Current temperature measured on the device"),
        e::child_lock(),
        e::enum_("sensor_mode", access::STATE, ["IN", "OU", "AL"]).with_description("IN - internal sensor, no heat protection. OU - external sensor, no heat protection. AL - internal sensor for room temperature, external for heat protection"),
        e::binary("high_temperature_protection_state", access::STATE_SET, "ON", "OFF").with_description("If temperature hit the HIGH temperature limit, it will turn off heating until it drops for amount of deadzone/hysteresis degrees"),
        e::binary("low_temperature_protection_state", access::STATE_SET, "ON", "OFF"),
        e::numeric("high_temperature_protection_setting", access::STATE_SET).with_unit("°C").with_description("Alarm temperature max").with_value_min(20).with_value_max(70).with_preset("default", 45, "Default value"),
        e::numeric("low_temperature_protection_setting", access::STATE_SET).with_unit("°C").with_description("Alarm temperature min").with_value_min(1).with_value_max(10).with_preset("default", 5, "Default value"),
        e::numeric("temperature_sensor", access::STATE).with_unit("°C").with_description("Floor temperature from external sensor"),
        e::numeric("deadzone_temperature", access::STATE_SET).with_unit("°C").with_description("Hysteresis").with_value_min(1).with_value_max(9).with_value_step(1).with_preset("default", 1, "Default value"),
        e::numeric("max_temperature", access::STATE_SET).with_unit("°C").with_description("Maximum temperature").with_value_min(20).with_value_max(70).with_preset("default", 35, "Default value"),
        e::numeric("error_status", access::STATE).with_description("Error status"),
    ],

    extend: [
        tuya::base(#{ time_start: "2000" }),
        tuya::datapoints([
            [16, "local_temperature", "divideBy10"],
            [50, "current_heating_setpoint", "divideBy10"],
            [102, "running_state", #{ lookup: #{ "idle": false, "heat": true } }],
            [103, "temperature_sensor", "divideBy10"],
            [106, "high_temperature_protection_state", "onOff"],
            [107, "low_temperature_protection_state", "onOff"],
            [109, "local_temperature_calibration", "divideBy10"],
            [110, "temperature_return_difference", "raw"],
            [111, "deadzone_temperature", "raw"],
            [112, "high_temperature_protection_setting", "raw"],
            [113, "low_temperature_protection_setting", "raw"],
            [114, "max_temperature", "raw"],
            [116, "sensor_mode", #{ lookup: #{ "IN": 0, "OU": 1, "AL": 2 } }],
            [125, "system_mode", "onOff"],
            [125, "state", "onOff"],
            [128, "preset", #{ lookup: #{ "auto": 1, "manual": 0, "mixed": 3 } }],
            [129, "child_lock", "lockUnlock"],
            [130, "error_status", "raw"],
        ]),
    ],
});
