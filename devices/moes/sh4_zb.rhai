// Moes SH4-ZB — Thermostatic radiator valve
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "SH4-ZB").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_fhn3negr" },
    ],
    model: "SH4-ZB",
    vendor: "Moes",
    description: "Thermostatic radiator valve",

    exposes: [
        e::battery(),
        e::child_lock(),
        e::binary("window_detection", access::ALL, true, false).with_description("Enables/disables window detection on the device").with_category("config"),
        e::binary("boost_heating", access::STATE_SET, "ON", "OFF"),
        e::numeric("boost_heating_countdown", access::STATE).with_unit("s").with_value_min(0).with_value_max(900),
        e::numeric("auto_setpoint_override", access::STATE_SET).with_unit("°C").with_value_min(0.5).with_value_max(30).with_value_step(0.5),
        e::climate().with_local_temperature(access::STATE, "Current temperature measured on the device").with_setpoint("current_heating_setpoint", 0, 30, 0.5, access::STATE_SET).with_local_temperature_calibration(-5, 5, 0.1, access::STATE_SET).with_preset(["auto", "manual", "holiday"], "Mode of this device (similar to system_mode)").with_running_state(["idle", "heat"], access::STATE, "The current running state"),
        e::numeric("comfort_temperature", access::STATE_SET).with_unit("°C").with_value_min(5).with_value_max(30).with_value_step(0.5),
        e::numeric("eco_temperature", access::STATE_SET).with_unit("°C").with_value_min(5).with_value_max(30).with_value_step(0.5),
        e::numeric("open_window_temperature", access::STATE_SET).with_unit("°C").with_value_min(5).with_value_max(30).with_value_step(0.5),
        e::numeric("window_detection_time", access::STATE_SET).with_unit("min").with_value_min(0).with_value_max(60),
        e::binary("online", access::STATE_SET, "ON", "OFF"),
        e::numeric("error_status", access::STATE).with_description("Error status"),
    ],

    extend: [
        tuya::base(#{ force_time_updates: true, time_start: "1970" }),
        tuya::datapoints([
            [2, "preset", #{ lookup: #{ "auto": tuya::enum_(0), "manual": tuya::enum_(1), "holiday": tuya::enum_(2) } }],
            [16, "current_heating_setpoint", "divideBy2"],
            [24, "local_temperature", "divideBy10"],
            [30, "child_lock", "lockUnlock"],
            [34, "battery", #{ scale: [0, 100, 50, 150] }],
            [45, "error_status", "raw"],
            [101, "comfort_temperature", "divideBy2"],
            [102, "eco_temperature", "divideBy2"],
            [104, "local_temperature_calibration", "divideBy10"],
            [105, "auto_setpoint_override", "divideBy2"],
            [106, "boost_heating", "onOff"],
            [107, "window_detection", "onOff"],
            [116, "open_window_temperature", "divideBy2"],
            [117, "window_detection_time", "raw"],
            [118, "boost_heating_countdown", "raw"],
            [120, "online", "onOffNotStrict"],
        ]),
    ],
});
