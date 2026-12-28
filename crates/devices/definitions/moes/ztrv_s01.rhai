// Moes ZTRV-S01 — Zigbee temperature control valve
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "ZTRV-S01").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ivdc0kwl" },
    ],
    model: "ZTRV-S01",
    vendor: "Moes",
    description: "Zigbee temperature control valve",

    exposes: [
        e::climate().with_local_temperature(access::STATE, "Current temperature measured on the device").with_setpoint("current_heating_setpoint", 5, 35, 0.5, access::STATE_SET).with_local_temperature_calibration(-10, 10, 0.5, access::STATE_SET).with_preset(["auto", "manual", "off", "on"], "Mode of this device (similar to system_mode)").with_running_state(["idle", "heat"], access::STATE, "The current running state"),
        e::binary("window_detection", access::ALL, true, false).with_description("Enables/disables window detection on the device").with_category("config"),
        e::child_lock(),
        e::binary("frost_protection", access::STATE_SET, "ON", "OFF"),
        e::binary("eco", access::STATE_SET, "ON", "OFF").with_description("Eco mode"),
        e::numeric("eco_temperature", access::STATE_SET).with_unit("°C").with_description("Eco temperature").with_value_min(5).with_value_max(35).with_value_step(0.5),
        e::binary("window", access::STATE, "OPENED", "CLOSED").with_description("Window status closed or open "),
        tuya::exposes::schedule_all_days(access::STATE_SET, "HH:MM/C HH:MM/C HH:MM/C HH:MM/C"),
        e::numeric("min_temperature", access::STATE_SET).with_unit("°C").with_description("Minimum temperature").with_value_min(5).with_value_max(15),
        e::numeric("max_temperature", access::STATE_SET).with_unit("°C").with_description("Maximum temperature").with_value_min(20).with_value_max(35),
        e::numeric("position", access::STATE).with_unit("%").with_description("Position"),
        e::battery(),
        e::enum_("screen_orientation", access::STATE_SET, ["0", "1"]).with_description("Screen orientation"),
    ],

    extend: [
        tuya::base(#{ time_start: "2000" }),
        tuya::datapoints([
            [2, "preset", #{ lookup: #{ "auto": tuya::enum_(0), "manual": tuya::enum_(1), "off": tuya::enum_(2), "on": tuya::enum_(3), "holiday": tuya::enum_(4) } }],
            [3, "running_state", #{ lookup: #{ "heat": 0, "idle": 1 } }],
            [6, "battery", "raw"],
            [7, "child_lock", #{ lookup: #{ "LOCK": true, "UNLOCK": false } }],
            [9, "max_temperature", "divideBy10"],
            [10, "min_temperature", "divideBy10"],
            [14, "window_detection", "raw"],
            [15, "window", #{ lookup: #{ "CLOSED": tuya::enum_(0), "OPENED": tuya::enum_(1) } }],
            [21, "holiday_temperature", "divideBy10"],
            [28, "schedule_monday", #{ schedule_day: 1, transitions: 4 }],
            [29, "schedule_tuesday", #{ schedule_day: 2, transitions: 4 }],
            [30, "schedule_wednesday", #{ schedule_day: 3, transitions: 4 }],
            [31, "schedule_thursday", #{ schedule_day: 4, transitions: 4 }],
            [32, "schedule_friday", #{ schedule_day: 5, transitions: 4 }],
            [33, "schedule_saturday", #{ schedule_day: 6, transitions: 4 }],
            [34, "schedule_sunday", #{ schedule_day: 7, transitions: 4 }],
            [36, "frost_protection", #{ lookup: #{ "ON": true, "OFF": false } }],
            [47, "local_temperature_calibration", "divideBy10"],
            [102, "position", "raw"],
            [103, "screen_orientation", #{ lookup: #{ "0": tuya::enum_(0), "1": tuya::enum_(1) } }],
            [105, "eco_temperature", "divideBy10"],
            [106, "eco", "onOff"],
            [108, "current_heating_setpoint", "divideBy10"],
            [109, "local_temperature", "divideBy10"],
        ]),
    ],
});
