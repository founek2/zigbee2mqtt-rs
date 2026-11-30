// Vareo HYT001ZB — Smart thermostat for electric floor heating or boilers
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "HYT001ZB").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_48ye65rk" },
    ],
    model: "HYT001ZB",
    vendor: "Vareo",
    description: "Smart thermostat for electric floor heating or boilers",

    exposes: [
        e::climate().with_setpoint("current_heating_setpoint", 5, 35, 0.5, access::STATE_SET).with_local_temperature(access::STATE, "Current temperature measured on the device").with_local_temperature_calibration(-9, 9, 0.5, access::STATE_SET).with_system_mode(["off", "heat"], access::STATE_SET, "Mode of this device").with_preset(["manual", "program", "holiday", "temporary"], "Mode of this device (similar to system_mode)").with_running_state(["idle", "heat"], access::STATE, "The current running state"),
        e::numeric("hysteresis", access::STATE_SET).with_unit("°C").with_description("Switching hysteresis").with_value_min(0.5).with_value_max(5).with_value_step(0.5),
        e::enum_("sensor_type", access::STATE_SET, ["internal", "external", "both"]).with_description("Temperature sensor selection"),
        e::numeric("holiday_temperature", access::STATE_SET).with_unit("°C").with_description("Setpoint in holiday mode").with_value_min(5).with_value_max(35).with_value_step(1),
        e::numeric("holiday_days", access::STATE_SET).with_unit("d").with_description("Holiday mode duration").with_value_min(1).with_value_max(30).with_value_step(1),
        e::numeric("fault", access::STATE).with_description("Fault bitmap (4 = external sensor error)"),
    ],

    extend: [
        tuya::base(#{ query_on_configure: true }),
        tuya::datapoints([
            [16, "local_temperature", "divideBy10"],
            [50, "current_heating_setpoint", "divideBy10"],
            [102, "running_state", #{ lookup: #{ "heat": true, "idle": false } }],
            [104, "holiday_days", "raw"],
            [105, "holiday_temperature", "raw"],
            [109, "local_temperature_calibration", "divideBy10"],
            [110, "hysteresis", "divideBy10"],
            [116, "sensor_type", #{ lookup: #{ "internal": tuya::enum_(0), "external": tuya::enum_(1), "both": tuya::enum_(2) } }],
            [125, "system_mode", #{ lookup: #{ "heat": true, "off": false } }],
            [128, "preset", #{ lookup: #{ "manual": tuya::enum_(0), "program": tuya::enum_(1), "holiday": tuya::enum_(2), "temporary": tuya::enum_(3) } }],
            [130, "fault", "raw"],
        ]),
    ],
});
