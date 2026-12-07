// THALEOS THAH202001 — Thermostatic radiator valve
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "THAH202001").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_m5r5nlxc" },
    ],
    model: "THAH202001",
    vendor: "THALEOS",
    description: "Thermostatic radiator valve",

    exposes: [
        e::battery(),
        e::battery_low(),
        e::climate().with_setpoint("current_heating_setpoint", 5, 30, 0.5, access::STATE_SET).with_local_temperature(access::STATE, "Current temperature measured on the device").with_preset(["manual", "eco", "away", "holiday"], "Mode of this device (similar to system_mode)").with_system_mode(["off", "heat"], access::STATE_SET, "Mode of this device").with_running_state(["idle", "heat"], access::STATE, "The current running state").with_local_temperature_calibration(-9.5, 9.5, 0.5, access::STATE_SET),
        e::binary("window_detection", access::STATE_SET, "ON", "OFF").with_description("Enable open window detection").with_category("config"),
        e::binary("window_open", access::STATE, "OPEN", "CLOSE").with_description("Open window detected (heating paused)").with_category("diagnostic"),
        e::binary("frost_protection", access::STATE_SET, "ON", "OFF").with_description("Anti-freeze protection").with_category("config"),
        e::binary("scale_protection", access::STATE_SET, "ON", "OFF").with_description("Anti-scale protection: periodically opens the valve fully to prevent it seizing up").with_category("config"),
        e::numeric("eco_temperature", access::STATE_SET).with_unit("°C").with_description("Eco temperature").with_category("config").with_value_min(5).with_value_max(30).with_value_step(0.5),
        e::numeric("away_temperature", access::STATE_SET).with_unit("°C").with_description("Temperature used in away preset").with_category("config").with_value_min(5).with_value_max(30).with_value_step(0.5),
        e::numeric("holiday_temperature", access::STATE_SET).with_unit("°C").with_description("Holiday temperature").with_category("config").with_value_min(5).with_value_max(30).with_value_step(0.5),
        e::numeric("operating_time", access::STATE).with_unit("h").with_description("Total operating time").with_category("diagnostic"),
        e::numeric("scale_protection_remaining_time", access::STATE).with_unit("h").with_description("Time remaining before the next anti-scale cycle").with_category("diagnostic"),
        e::numeric("error", access::STATE).with_description("Device error code").with_category("diagnostic"),
    ],

    extend: [
        tuya::base(#{ force_time_updates: true, time_start: "1970" }),
        tuya::datapoints([
            [2, (), #{ from: |v, meta| switch v {
                1 => #{ system_mode: "heat", preset: "eco" },
                2 => #{ system_mode: "heat", preset: "away" },
                3 => #{ system_mode: "heat", preset: "holiday" },
                4 => #{ system_mode: "off" },
                _ => #{ system_mode: "heat", preset: "manual" },
            } }],
            [2, "preset", #{ lookup: #{ "manual": tuya::enum_(0), "eco": tuya::enum_(1), "away": tuya::enum_(2), "holiday": tuya::enum_(3) } }],
            [2, "system_mode", #{ lookup: #{ "heat": tuya::enum_(0), "off": tuya::enum_(4) } }],
            [3, "running_state", #{ lookup: #{ "heat": tuya::enum_(0), "idle": tuya::enum_(1) } }],
            [4, "current_heating_setpoint", "divideBy10"],
            [5, "local_temperature", "divideBy10"],
            [6, "battery", "raw"],
            [14, "window_detection", "onOff"],
            [15, "window_open", #{ lookup: #{ "OPEN": tuya::enum_(0), "CLOSE": tuya::enum_(1) } }],
            [21, "holiday_temperature", "divideBy10"],
            [24, "eco_temperature", "divideBy10"],
            [25, "away_temperature", "divideBy10"],
            [35, (), "errorOrBatteryLow"],
            [36, "frost_protection", "onOff"],
            [39, "scale_protection", "onOff"],
            [47, "local_temperature_calibration", "divideBy10"],
            [101, "operating_time", "divideBy10"],
            [102, "scale_protection_remaining_time", "divideBy10"],
        ]),
    ],
});
