// MAZDA TR-M2Z — Thermostatic radiator valve
// Port of the zigbee-herdsman-converters definition (src/devices/mazda.ts, "TR-M2Z").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_k6rdmisz" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_k6rdmisz" },
    ],
    model: "TR-M2Z",
    vendor: "MAZDA",
    description: "Thermostatic radiator valve",

    exposes: [
        e::battery(),
        e::child_lock(),
        e::binary("window_detection", access::STATE_SET, "ON", "OFF").with_description("Enables/disables window detection on the device").with_category("config"),
        e::binary("window_open", access::STATE, true, false).with_description("Indicates if window is open").with_category("diagnostic"),
        tuya::exposes::frost_protection(),
        e::binary("alarm_switch", access::STATE, "ON", "OFF").with_description("Thermostat in error state"),
        e::numeric("comfort_temperature", access::STATE_SET).with_unit("°C").with_description("Comfort mode temperature").with_category("config").with_value_min(5).with_value_max(35),
        e::numeric("eco_temperature", access::STATE_SET).with_unit("°C").with_description("Eco mode temperature").with_category("config").with_value_min(5).with_value_max(35),
        e::numeric("holiday_temperature", access::STATE_SET).with_unit("°C").with_description("Holiday mode temperature").with_category("config").with_value_min(5).with_value_max(35),
        e::numeric("temperature_sensitivity", access::STATE_SET).with_unit("°C").with_description("Temperature sensitivity").with_value_min(0.5).with_value_max(5).with_value_step(0.5),
        e::climate().with_system_mode(["off", "heat"], access::STATE_SET, "Basic modes").with_local_temperature(access::STATE, "Current temperature measured on the device").with_setpoint("current_heating_setpoint", 5, 35, 0.5, access::STATE_SET).with_preset(["schedule", "eco", "comfort", "frost_protection", "holiday"], "Mode of this device (similar to system_mode)").with_running_state(["idle", "heat"], access::STATE, "The current running state").with_system_mode(["off", "heat"], access::STATE, "Only for Homeassistant").with_local_temperature_calibration(-9.5, 15, 0.5, access::STATE_SET),
        tuya::exposes::schedule_all_days(access::STATE_SET, "HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C"),
    ],

    extend: [
        tuya::base(#{ time_start: "2000" }),
        tuya::datapoints([
            [2, (), #{ mode_map: #{ from: #{ "0": #{ running_mode: "manual", system_mode: "heat", preset: "none" }, "1": #{ running_mode: "schedule", system_mode: "heat", preset: "schedule" }, "2": #{ running_mode: "eco", system_mode: "heat", preset: "eco" }, "3": #{ running_mode: "comfort", system_mode: "heat", preset: "comfort" }, "4": #{ running_mode: "frost_protection", system_mode: "heat", preset: "frost_protection" }, "5": #{ running_mode: "holiday", system_mode: "heat", preset: "holiday" }, "6": #{ running_mode: "off", system_mode: "off", preset: "none" } }, to: #{  } } }],
            [2, "system_mode", #{ mode_map: #{ from: #{  }, to: #{ "heat": tuya::enum_(0), "off": tuya::enum_(6) } } }],
            [2, "preset", #{ mode_map: #{ from: #{  }, to: #{ "none": tuya::enum_(0), "schedule": tuya::enum_(1), "eco": tuya::enum_(2), "comfort": tuya::enum_(3), "frost_protection": tuya::enum_(4), "holiday": tuya::enum_(5) } } }],
            [3, "running_state", #{ lookup: #{ "heat": 1, "idle": 0 } }],
            [4, "current_heating_setpoint", "divideBy10"],
            [5, "local_temperature", "divideBy10"],
            [6, "battery", "raw"],
            [7, "child_lock", "lockUnlock"],
            [14, "window_detection", "onOff"],
            [15, "window_open", "trueFalseEnum0"],
            [21, "holiday_temperature", "divideBy10"],
            [28, "schedule_monday", #{ schedule_day: 1, transitions: 6 }],
            [29, "schedule_tuesday", #{ schedule_day: 2, transitions: 6 }],
            [30, "schedule_wednesday", #{ schedule_day: 3, transitions: 6 }],
            [31, "schedule_thursday", #{ schedule_day: 4, transitions: 6 }],
            [32, "schedule_friday", #{ schedule_day: 5, transitions: 6 }],
            [33, "schedule_saturday", #{ schedule_day: 6, transitions: 6 }],
            [34, "schedule_sunday", #{ schedule_day: 7, transitions: 6 }],
            [35, "alarm_switch", "onOff"],
            [36, "frost_protection", "onOff"],
            [47, "local_temperature_calibration", "divideBy10"],
            [102, "temperature_sensitivity", "divideBy10"],
            [103, "eco_temperature", "divideBy10"],
            [104, "comfort_temperature", "divideBy10"],
            [105, "frost_temperature", "divideBy10"],
        ]),
    ],
});
