// Tuya TGM50-ZB — Beok wall thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TGM50-ZB").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_mwomyz5n" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_cvub6xbb" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_cvub6xbb" },
    ],
    model: "TGM50-ZB",
    vendor: "Tuya",
    description: "Beok wall thermostat",

    exposes: [
        e::child_lock(),
        e::enum_("sensor", access::STATE_SET, ["internal", "external", "both"]).with_description("Select temperature sensor to use").with_category("config"),
        e::climate().with_system_mode(["off", "heat"], access::STATE_SET, "Mode of this device").with_preset(["manual", "auto", "eco"], "Mode of this device (similar to system_mode)").with_setpoint("current_heating_setpoint", 5, 35, 0.5, access::STATE_SET).with_running_state(["idle", "heat"], access::STATE, "The current running state").with_local_temperature(access::STATE, "Current temperature measured on the device").with_local_temperature_calibration(-9.9, 9.9, 0.1, access::STATE_SET),
        e::enum_("backlight_mode", access::STATE_SET, ["off", "always_low", "always_mid", "always_high"]).with_description("Intensity of the backlight"),
        e::binary("frost_protection", access::STATE_SET, "ON", "OFF").with_description("Antifreeze function"),
        e::numeric("max_temperature_limit", access::STATE_SET).with_unit("°C").with_description("Maximum upper temperature").with_value_min(15).with_value_max(90).with_value_step(0.5).with_preset("default", 60, "Default value"),
        e::numeric("temperature_delta", access::STATE_SET).with_unit("°C").with_description("The delta between local_temperature and current_heating_setpoint to trigger Heat").with_value_min(0.5).with_value_max(10).with_value_step(0.5).with_preset("default", 1, "Default value"),
        e::binary("factory_reset", access::STATE_SET, "ON", "OFF").with_description("Full factory reset, use with caution!"),
    ],

    extend: [
        tuya::base(#{ time_start: "1970" }),
        tuya::datapoints([
            [1, "system_mode", #{ lookup: #{ "heat": true, "off": false } }],
            [2, "current_heating_setpoint", "divideBy10"],
            [3, "local_temperature", "divideBy10"],
            [4, "preset", #{ lookup: #{ "manual": tuya::enum_(0), "auto": tuya::enum_(1), "eco": tuya::enum_(3) } }],
            [9, "child_lock", "lockUnlock"],
            [15, "max_temperature_limit", "divideBy10"],
            [19, "local_temperature_calibration", "divideBy10"],
            [101, "running_state", #{ lookup: #{ "heat": tuya::enum_(1), "idle": tuya::enum_(0) } }],
            [102, "frost_protection", "onOff"],
            [103, "factory_reset", "onOff"],
            [106, "sensor", #{ lookup: #{ "internal": tuya::enum_(0), "external": tuya::enum_(1), "both": tuya::enum_(2) } }],
            [107, "temperature_delta", "divideBy10"],
            [110, "backlight_mode", #{ lookup: #{ "off": tuya::enum_(0), "always_low": tuya::enum_(1), "always_mid": tuya::enum_(2), "always_high": tuya::enum_(3) } }],
        ]),
    ],
});
