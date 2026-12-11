// Moes ZHT-SR — Smart ring thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "ZHT-SR").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_lpedvtvr" },
    ],
    model: "ZHT-SR",
    vendor: "Moes",
    description: "Smart ring thermostat",

    exposes: [
        e::climate().with_setpoint("current_heating_setpoint", 5, 45, 0.5, access::STATE_SET).with_local_temperature(access::STATE, "Current temperature measured on the device").with_local_temperature_calibration(-10, 10, 1, access::STATE_SET).with_system_mode(["off", "heat"], access::STATE_SET, "Mode of this device").with_running_state(["idle", "heat"], access::STATE, "The current running state").with_preset(["Manual", "Temporary manual", "Program", "Eco"], "Mode of this device (similar to system_mode)"),
        e::numeric("eco_temperature", access::STATE_SET).with_unit("°C").with_description("Temperature for eco mode").with_value_min(10).with_value_max(30),
        e::child_lock(),
        e::numeric("deadzone_temperature", access::STATE_SET).with_unit("°C").with_description("The delta between local_temperature and current_heating_setpoint to trigger Heat").with_value_min(0.5).with_value_max(5).with_value_step(0.5),
        e::numeric("max_temperature_limit", access::STATE_SET).with_unit("°C").with_description("Maximum temperature limit. Cuts the thermostat out regardless of air temperature if the external floor sensor exceeds this temperature. Only used by the thermostat when in AL sensor mode.").with_value_min(35).with_value_max(45),
        e::numeric("min_temperature_limit", access::STATE_SET).with_unit("°C").with_description("Minimum temperature limit for frost protection. Turns the thermostat on regardless of setpoint if the temperature drops below this.").with_value_min(1).with_value_max(15),
        e::enum_("sensor_mode", access::STATE, ["IN", "OU", "AL"]).with_description("IN - internal sensor, no heat protection. OU - external sensor, no heat protection. AL - internal sensor for room temperature, external for heat protection"),
        e::numeric("floor_temperature", access::STATE).with_unit("°C").with_description("Floor temperature"),
        e::numeric("high_protect_temperature", access::STATE_SET).with_unit("°C").with_description("High protect temperature").with_value_min(10).with_value_max(70),
        e::numeric("low_protect_temperature", access::STATE_SET).with_unit("°C").with_description("Low protect temperature").with_value_min(0).with_value_max(10),
        e::numeric("backlight_brightness", access::STATE_SET).with_unit("%").with_description("Backlight brightness").with_value_min(0).with_value_max(100),
        e::enum_("screen_time", access::STATE_SET, ["10_seconds", "20_seconds", "30_seconds", "40_seconds", "50_seconds", "60_seconds"]).with_description("Screen on time").with_category("config"),
        e::binary("rgb_light", access::STATE_SET, "ON", "OFF"),
    ],

    extend: [
        tuya::base(#{ time_start: "1970" }),
        tuya::datapoints([
            [1, "system_mode", #{ lookup: #{ "off": false, "heat": true } }],
            [2, "preset", #{ lookup: #{ "Manual": 0, "Temporary manual": 1, "Program": 2, "Eco": 3 } }],
            [16, "local_temperature", "divideBy10"],
            [18, "min_temperature_limit", "divideBy10"],
            [32, "sensor_mode", #{ lookup: #{ "IN": 0, "AL": 1, "OU": 2 } }],
            [34, "max_temperature_limit", "divideBy10"],
            [39, "child_lock", "lockUnlock"],
            [47, "running_state", #{ lookup: #{ "heat": 0, "idle": 1 } }],
            [48, "backlight_brightness", "raw"],
            [50, "current_heating_setpoint", "divideBy10"],
            [101, "local_temperature_calibration", "localTemperatureCalibration_256"],
            [109, "floor_temperature", "divideBy10"],
            [110, "deadzone_temperature", "divideBy10"],
            [111, "high_protect_temperature", "divideBy10"],
            [112, "low_protect_temperature", "divideBy10"],
            [113, "eco_temperature", "divideBy10"],
            [114, "screen_time", #{ lookup: #{ "10_seconds": 0, "20_seconds": 1, "30_seconds": 2, "40_seconds": 3, "50_seconds": 4, "60_seconds": 5 } }],
            [115, "rgb_light", #{ lookup: #{ "ON": true, "OFF": false } }],
        ]),
    ],
});
