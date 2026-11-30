// HeatHUB HHST001 — Fan coil thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "HHST001").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_q12rv9gj" },
    ],
    model: "HHST001",
    vendor: "HeatHUB",
    description: "Fan coil thermostat",

    exposes: [
        e::binary("state", access::STATE_SET, "ON", "OFF").with_description("Turn the thermostat ON/OFF"),
        e::climate().with_local_temperature(access::STATE, "Current temperature measured on the device").with_system_mode(["cool", "heat", "fan_only"], access::STATE_SET, "Mode of this device").with_setpoint("current_heating_setpoint", 5, 45, 0.5, access::STATE_SET).with_fan_mode(["auto", "high", "medium", "low", "off"], access::STATE_SET, "Mode of the fan").with_local_temperature_calibration(-9, 9, 0.1, access::STATE_SET),
        e::numeric("deadzone_temperature", access::STATE_SET).with_description("The difference between the local temperature that triggers heating and the set temperature").with_value_min(1).with_value_max(5).with_value_step(1).with_preset("default", 1, "Default value"),
        e::numeric("min_temperature", access::STATE_SET).with_unit("°C").with_description("Minimum temperature").with_value_min(5).with_value_max(15),
        e::numeric("max_temperature", access::STATE_SET).with_unit("°C").with_description("Maximum temperature").with_value_min(35).with_value_max(45),
        e::child_lock(),
        e::humidity(),
        e::binary("manual_mode", access::STATE_SET, "Auto", "Manual").with_description("Manual = Manual or Schedule = Auto"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff"],
            [2, "system_mode", #{ lookup: #{ "cool": tuya::enum_(0), "heat": tuya::enum_(1), "fan_only": tuya::enum_(2) } }],
            [16, "current_heating_setpoint", "divideBy10"],
            [19, "max_temperature", "divideBy10"],
            [18, "max_temperature_f", "raw"],
            [20, "min_temperature_f", "raw"],
            [21, "local_temperature_f", "raw"],
            [24, "local_temperature", "divideBy10"],
            [26, "min_temperature", "divideBy10"],
            [102, "local_temperature_calibration", "divideBy10"],
            [103, "local_temperature_calibration_f", "raw"],
            [104, "deadzone_temperature", "raw"],
            [105, "deadzone_temperature_f", "raw"],
            [28, "fan_mode", #{ lookup: #{ "auto": tuya::enum_(0), "high": tuya::enum_(1), "medium": tuya::enum_(2), "low": tuya::enum_(3), "off": tuya::enum_(4) } }],
            [40, "child_lock", "lockUnlock"],
            [44, "current_heating_setpoint_f", "raw"],
            [46, "temperature_scale", "raw"],
            [101, "manual_mode", #{ lookup: #{ "Auto": tuya::enum_(0), "Manual": tuya::enum_(1), "Tempoary": tuya::enum_(2) } }],
            [113, "humidity", "raw"],
        ]),
    ],
});
