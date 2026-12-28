// Tuya TRV602 — Thermostatic radiator valve.
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TRV602").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_9mjy74mp" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_rtrmfadk" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_9mjy74mp" },
    ],
    model: "TRV602",
    vendor: "Tuya",
    description: "Thermostatic radiator valve.",
    white_label: [
        #{ vendor: "Moes", model: "TRV801", description: "Thermostatic radiator valve", fingerprint: [#{ manufacturer_name: "_TZE204_9mjy74mp" }, #{ manufacturer_name: "_TZE200_9mjy74mp" }] },
    ],

    exposes: [
        e::battery(),
        e::child_lock(),
        e::numeric("max_temperature", access::STATE_SET).with_unit("°C").with_description("Maximum temperature").with_value_min(15).with_value_max(35),
        e::numeric("min_temperature", access::STATE_SET).with_unit("°C").with_description("Minimum temperature").with_value_min(1).with_value_max(15),
        e::numeric("position", access::STATE).with_unit("%").with_description("Position"),
        e::window_detection(),
        e::binary("window", access::STATE, "OPEN", "CLOSE").with_description("Window status closed or open "),
        e::binary("alarm_switch", access::STATE, "ON", "OFF").with_description("Thermostat in error state"),
        e::climate().with_local_temperature(access::STATE, "Current temperature measured on the device").with_setpoint("current_heating_setpoint", 5, 35, 0.5, access::STATE_SET).with_local_temperature_calibration(-30, 30, 0.1, access::STATE_SET).with_preset(["auto", "manual", "off", "on"], "MANUAL MODE ☝ - In this mode, the device executes manual temperature setting. When the set temperature is lower than the \"minimum temperature\", the valve is closed (forced closed). AUTO MODE ⏱ - In this mode, the device executes a preset week programming temperature time and temperature. ON - In this mode, the thermostat stays open OFF - In this mode, the thermostat stays closed").with_system_mode(["auto", "heat", "off"], access::STATE, "Mode of this device").with_running_state(["idle", "heat"], access::STATE, "The current running state"),
        tuya::exposes::schedule_all_days(access::STATE_SET, "HH:MM/C HH:MM/C HH:MM/C HH:MM/C"),
        e::enum_("display_brightness", access::STATE_SET, ["high", "medium", "low"]).with_description("Display brightness"),
        e::enum_("screen_orientation", access::STATE_SET, ["up", "right", "down", "left"]).with_description("Screen orientation"),
        e::enum_("mode", access::STATE_SET, ["comfort", "eco"]).with_description("Hysteresis - comfort > switches off/on exactly at reached temperature with valve smooth from 0 to 100%, eco > 0.5 degrees above or below, valve either 0 or 100%"),
    ],

    extend: [
        tuya::base(#{ force_time_updates: true, time_start: "1970" }),
        tuya::datapoints([
            [1, (), #{ system_mode_and_preset: "system_mode" }],
            [1, "system_mode", #{ system_mode_and_preset: "system_mode" }],
            [1, "preset", #{ system_mode_and_preset: "preset" }],
            [2, "current_heating_setpoint", "divideBy10"],
            [3, "local_temperature", "divideBy10"],
            [6, "running_state", #{ lookup: #{ "heat": 1, "idle": 0 } }],
            [7, "window", #{ lookup: #{ "OPEN": 1, "CLOSE": 0 } }],
            [8, "window_detection", "onOff"],
            [12, "child_lock", "lockUnlock"],
            [13, "battery", "raw"],
            [14, "alarm_switch", "onOffNotStrict"],
            [15, "min_temperature", "divideBy10"],
            [16, "max_temperature", "divideBy10"],
            [17, "schedule_monday", #{ schedule_day: 1, transitions: 4 }],
            [18, "schedule_tuesday", #{ schedule_day: 2, transitions: 4 }],
            [19, "schedule_wednesday", #{ schedule_day: 3, transitions: 4 }],
            [20, "schedule_thursday", #{ schedule_day: 4, transitions: 4 }],
            [21, "schedule_friday", #{ schedule_day: 5, transitions: 4 }],
            [22, "schedule_saturday", #{ schedule_day: 6, transitions: 4 }],
            [23, "schedule_sunday", #{ schedule_day: 7, transitions: 4 }],
            [101, "local_temperature_calibration", "divideBy10"],
            [108, "position", "divideBy10"],
            [111, "display_brightness", #{ lookup: #{ "high": tuya::enum_(0), "medium": tuya::enum_(1), "low": tuya::enum_(2) } }],
            [113, "screen_orientation", #{ lookup: #{ "up": tuya::enum_(0), "right": tuya::enum_(1), "down": tuya::enum_(2), "left": tuya::enum_(3) } }],
            [114, "mode", #{ lookup: #{ "comfort": tuya::enum_(0), "eco": tuya::enum_(1) } }],
        ]),
    ],
});
