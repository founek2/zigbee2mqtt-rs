// Namron 4512752/4512753 — Touch thermostat 16A 2.0
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512752/4512753").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_p3lqqy2r" },
    ],
    model: "4512752/4512753",
    vendor: "Namron",
    description: "Touch thermostat 16A 2.0",

    exposes: [
        e::enum_("mode", access::STATE_SET, ["regulator", "thermostat"]).with_description("Controls how the operating mode of the device. Possible values: regulator (open-loop controller), thermostat (control with target temperature)"),
        e::enum_("regulator_period", access::STATE_SET, ["15min", "30min", "45min", "60min", "90min"]).with_label("Regulator cycle duration").with_description("Regulator cycle duration. Not applicable when in thermostat mode."),
        e::numeric("regulator_set_point", access::STATE_SET).with_unit("%").with_description("Desired heating set point (%) when in regulator mode.").with_value_min(0).with_value_max(95),
        e::climate().with_system_mode(["off", "heat"], access::STATE_SET, "Whether the thermostat is turned on or off").with_preset(["manual", "home", "away"], "Mode of this device (similar to system_mode)").with_local_temperature(access::STATE, "Current temperature measured on the device").with_local_temperature_calibration(-9, 9, 1, access::STATE_SET).with_running_state(["idle", "heat"], access::STATE, "The current running state").with_setpoint("current_heating_setpoint", 5, 35, 1, access::STATE_SET),
        e::current(),
        e::power(),
        e::energy(),
        e::voltage(),
        e::enum_("sensor", access::STATE_SET, ["air_sensor", "floor_sensor", "both"]).with_description("Select temperature sensor to use").with_category("config"),
        e::numeric("local_temperature", access::STATE).with_unit("°C").with_description("Current temperature measured with internal sensor").with_value_step(1),
        e::numeric("local_temperature_floor", access::STATE).with_unit("°C").with_description("Current temperature measured on the external sensor (floor)").with_value_step(1),
        e::child_lock(),
        e::window_detection().with_label("Open window detection"),
        e::numeric("hysteresis", access::STATE_SET).with_unit("°C").with_description("The offset from the target temperature in which the temperature has to change for the heating state to change. This is to prevent erratically turning on/off when the temperature is close to the target.").with_value_min(1).with_value_max(9).with_value_step(1),
        e::numeric("max_temperature_protection", access::STATE_SET).with_unit("°C").with_description("Max guarding temperature").with_value_min(20).with_value_max(95).with_value_step(1),
    ],

    extend: [
        tuya::base(#{ time_start: "2000" }),
        tuya::datapoints([
            [1, "system_mode", #{ lookup: #{ "off": false, "heat": true } }],
            [2, "preset", #{ lookup: #{ "manual": tuya::enum_(0), "home": tuya::enum_(1), "away": tuya::enum_(2) } }],
            [16, "current_heating_setpoint", "raw"],
            [24, "local_temperature", "raw"],
            [28, "local_temperature_calibration", "raw"],
            [30, "child_lock", "lockUnlock"],
            [101, "local_temperature_floor", "raw"],
            [102, "sensor", #{ lookup: #{ "air_sensor": tuya::enum_(0), "floor_sensor": tuya::enum_(1), "both": tuya::enum_(2) } }],
            [103, "hysteresis", "raw"],
            [104, "running_state", #{ lookup: #{ "idle": false, "heat": true } }],
            [106, "window_detection", "onOff"],
            [107, "max_temperature_protection", "raw"],
            [108, "mode", #{ lookup: #{ "regulator": tuya::enum_(0), "thermostat": tuya::enum_(1) } }],
            [109, "regulator_period", #{ lookup: #{ "15min": tuya::enum_(0), "30min": tuya::enum_(1), "45min": tuya::enum_(2), "60min": tuya::enum_(3), "90min": tuya::enum_(4) } }],
            [110, "regulator_set_point", "raw"],
            [120, "current", "divideBy10"],
            [121, "voltage", "raw"],
            [122, "power", "raw"],
            [123, "energy", "divideBy100"],
        ]),
    ],
});
