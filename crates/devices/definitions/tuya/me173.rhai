// Ecobuy Well ME173 — Thermostatic radiator valve
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ME173").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_nhxzhga5" },
    ],
    model: "ME173",
    vendor: "Ecobuy Well",
    description: "Thermostatic radiator valve",

    exposes: [
        e::child_lock(),
        e::battery(),
        e::climate().with_setpoint("current_heating_setpoint", 5, 35, 0.5, access::STATE_SET).with_local_temperature(access::STATE, "Current temperature measured on the device").with_system_mode(["off", "heat", "auto"], access::STATE_SET, "Mode of this device").with_preset(["schedule", "manual", "off", "eco", "comfort", "boost"], "Mode of this device (similar to system_mode)").with_running_state(["idle", "heat"], access::STATE, "The current running state").with_local_temperature_calibration(-9, 9, 1, access::STATE_SET),
        tuya::exposes::schedule_all_days(access::STATE_SET, "HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C"),
        e::numeric("eco_temperature", access::STATE_SET).with_unit("°C").with_description("Eco temperature").with_value_min(10).with_value_max(20).with_value_step(0.5),
        e::numeric("comfort_temperature", access::STATE_SET).with_unit("°C").with_description("Comfort temperature").with_value_min(10).with_value_max(25).with_value_step(0.5),
        e::binary("window_detection", access::STATE_SET, "ON", "OFF").with_description("Enable open window detection"),
        e::binary("window_open", access::STATE, "OPEN", "CLOSE").with_description("Window status"),
        e::binary("scale_protection", access::STATE_SET, "ON", "OFF").with_description("Opens the valve fully for 30 seconds every two weeks to prevent scaling (displays \"Ad\")"),
        e::binary("frost_protection", access::STATE_SET, "ON", "OFF").with_description("Opens the valve below 5 В°C and closes it again at 8 В°C, also when the valve is off"),
        e::numeric("error", access::STATE).with_description("If NTC is damaged, \"Er\" will be on the TRV display."),
        e::enum_("display_orientation", access::STATE_SET, ["left", "right"]).with_description("Display orientation"),
        e::numeric("boost_time", access::STATE_SET).with_unit("min").with_description("Duration of the boost preset, which heats at 35 В°C").with_value_min(0).with_value_max(180),
        e::numeric("boost_timeset_countdown", access::STATE).with_unit("min").with_description("Remaining boost time"),
    ],

    extend: [
        tuya::base(#{ time_start: "1970" }),
        tuya::datapoints([
            [2, (), #{ mode_map: #{ from: #{ "0": #{ running_mode: "schedule", system_mode: "auto", preset: "schedule" }, "1": #{ running_mode: "manual", system_mode: "heat", preset: "manual" }, "2": #{ running_mode: "off", system_mode: "off", preset: "off" }, "3": #{ running_mode: "eco", system_mode: "heat", preset: "eco" }, "4": #{ running_mode: "comfort", system_mode: "heat", preset: "comfort" }, "5": #{ running_mode: "boost", system_mode: "heat", preset: "boost" } }, to: #{  } } }],
            [2, "preset", #{ mode_map: #{ from: #{  }, to: #{ "schedule": tuya::enum_(0), "manual": tuya::enum_(1), "off": tuya::enum_(2), "eco": tuya::enum_(3), "comfort": tuya::enum_(4), "boost": tuya::enum_(5) } } }],
            [2, "system_mode", #{ mode_map: #{ from: #{  }, to: #{ "auto": tuya::enum_(0), "heat": tuya::enum_(1), "off": tuya::enum_(2) } } }],
            [3, "running_state", #{ lookup: #{ "heat": tuya::enum_(0), "idle": tuya::enum_(1) } }],
            [4, "current_heating_setpoint", "divideBy10"],
            [5, "local_temperature", "divideBy10"],
            [6, "battery", "raw"],
            [7, "child_lock", "lockUnlock"],
            [14, "window_detection", "onOff"],
            [15, "window_open", #{ lookup: #{ "OPEN": tuya::enum_(0), "CLOSE": tuya::enum_(1) } }],
            [28, "schedule_monday", #{ schedule_day: 1, transitions: 6 }],
            [29, "schedule_tuesday", #{ schedule_day: 2, transitions: 6 }],
            [30, "schedule_wednesday", #{ schedule_day: 3, transitions: 6 }],
            [31, "schedule_thursday", #{ schedule_day: 4, transitions: 6 }],
            [32, "schedule_friday", #{ schedule_day: 5, transitions: 6 }],
            [33, "schedule_saturday", #{ schedule_day: 6, transitions: 6 }],
            [34, "schedule_sunday", #{ schedule_day: 7, transitions: 6 }],
            [35, "error", "raw"],
            [36, "frost_protection", "onOff"],
            [39, "scale_protection", "onOff"],
            // whole degrees, reported back as int8 or int32
            [47, "local_temperature_calibration", #{
                from: |v, meta| if v > 0x7fffffff { v - 0x100000000 } else if v > 127 { v - 256 } else { v },
                to: |v, meta| v,
            }],
            [101, "comfort_temperature", "divideBy10"],
            [103, "boost_time", "raw"],
            [104, "boost_timeset_countdown", "raw"],
            [105, "eco_temperature", "divideBy10"],
            [107, "display_orientation", #{ lookup: #{ "left": tuya::enum_(0), "right": tuya::enum_(1) } }],
        ]),
    ],
});
