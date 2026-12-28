// Beok BOT-R9V-ZB — Wall-mount thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "BOT-R9V-ZB").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_wc2w9t1s" },
    ],
    model: "BOT-R9V-ZB",
    vendor: "Beok",
    description: "Wall-mount thermostat",

    exposes: [
        e::climate().with_setpoint("current_heating_setpoint", 5, 60, 0.5, access::STATE_SET).with_local_temperature(access::STATE, "Current temperature measured on the device").with_local_temperature_calibration(-9.9, 9.9, 0.1, access::STATE_SET).with_system_mode(["off", "heat"], access::STATE_SET, "Mode of this device").with_running_state(["idle", "heat"], access::STATE, "The current running state").with_preset(["auto", "manual", "eco"], "Mode of this device (similar to system_mode)"),
        e::child_lock(),
        e::battery(),
        e::enum_("valve_state", access::STATE, ["open", "close"]).with_description("Valve state (open/close)"),
        e::binary("frost", access::STATE_SET, "ON", "OFF").with_description("Frost protection mode"),
        e::numeric("deadzone_temperature", access::STATE_SET).with_unit("°C").with_description("Temperature deadzone (hysteresis)").with_value_min(0).with_value_max(5).with_value_step(0.5),
        e::numeric("min_temperature_limit", access::STATE_SET).with_unit("°C").with_description("Minimum temperature limit").with_value_min(5).with_value_max(30).with_value_step(0.5),
        e::numeric("max_temperature_limit", access::STATE_SET).with_unit("°C").with_description("Maximum temperature limit").with_value_min(15).with_value_max(60).with_value_step(0.5),
        e::numeric("eco_temperature", access::STATE_SET).with_unit("°C").with_description("Eco mode temperature").with_value_min(5).with_value_max(30).with_value_step(0.5),
        tuya::exposes::schedule_all_days(access::STATE_SET, "HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C"),
    ],

    extend: [
        tuya::base(#{ time_start: "1970" }),
        tuya::datapoints([
            [1, "system_mode", #{ lookup: #{ "heat": true, "off": false } }],
            [2, "preset", #{ lookup: #{ "auto": tuya::enum_(0), "manual": tuya::enum_(1), "eco": tuya::enum_(2) } }],
            [10, "frost", "onOff"],
            [16, "current_heating_setpoint", "divideBy10"],
            [18, "min_temperature_limit", "divideBy10"],
            [19, "max_temperature_limit", "divideBy10"],
            [24, "local_temperature", "divideBy10"],
            [36, (), #{ from: |v, meta| {
                let open = v == "open" || v == true || v == 1;
                #{ valve_state: if open { "open" } else { "close" }, running_state: if open { "heat" } else { "idle" } }
            } }],
            [40, "child_lock", "lockUnlock"],
            [65, "schedule_monday", #{ schedule_day: 1, transitions: 6 }],
            [66, "schedule_tuesday", #{ schedule_day: 2, transitions: 6 }],
            [67, "schedule_wednesday", #{ schedule_day: 3, transitions: 6 }],
            [68, "schedule_thursday", #{ schedule_day: 4, transitions: 6 }],
            [69, "schedule_friday", #{ schedule_day: 5, transitions: 6 }],
            [70, "schedule_saturday", #{ schedule_day: 6, transitions: 6 }],
            [71, "schedule_sunday", #{ schedule_day: 7, transitions: 6 }],
            [107, "battery", "raw"],
            [109, "local_temperature_calibration", "divideBy10"],
            [112, "deadzone_temperature", "divideBy10"],
            [116, "eco_temperature", "divideBy10"],
        ]),
    ],
});
