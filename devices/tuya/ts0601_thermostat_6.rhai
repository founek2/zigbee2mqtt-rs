// Tuya TS0601_thermostat_6 — Thermostatic radiator valve
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_thermostat_6").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_cgr0rhza" },
    ],
    model: "TS0601_thermostat_6",
    vendor: "Tuya",
    description: "Thermostatic radiator valve",

    exposes: [
        e::child_lock(),
        e::battery(),
        e::binary("open_window", access::STATE_SET, "ON", "OFF").with_description("Enables/disables the status on the device"),
        e::window_detection(),
        e::battery_low(),
        e::climate().with_setpoint("current_heating_setpoint", 5, 35, 0.5, access::STATE_SET).with_local_temperature(access::STATE, "Current temperature measured on the device").with_preset(["manual", "schedule", "eco", "comfort", "antifrost", "off"], "Mode of this device (similar to system_mode)").with_system_mode(["off", "heat"], access::STATE, "Mode of this device").with_local_temperature_calibration(-12, 12, 1, access::STATE_SET),
        e::text("schedule_monday", access::STATE_SET).with_description("Schedule for monday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
        e::text("schedule_tuesday", access::STATE_SET).with_description("Schedule for tuesday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
        e::text("schedule_wednesday", access::STATE_SET).with_description("Schedule for wednesday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
        e::text("schedule_thursday", access::STATE_SET).with_description("Schedule for thursday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
        e::text("schedule_friday", access::STATE_SET).with_description("Schedule for friday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
        e::text("schedule_saturday", access::STATE_SET).with_description("Schedule for saturday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
        e::text("schedule_sunday", access::STATE_SET).with_description("Schedule for sunday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
        e::numeric("comfort_temperature", access::STATE_SET).with_unit("°C").with_description("Comfort temperature").with_value_min(5).with_value_max(35),
        e::numeric("eco_temperature", access::STATE_SET).with_unit("°C").with_description("Eco temperature").with_value_min(5).with_value_max(35),
        e::binary("scale_protection", access::STATE_SET, "ON", "OFF").with_description("If the heat sink is not fully opened within two weeks or is not used for a long time, the valve will be blocked due to silting up and the heat sink will not be able to be used. To ensure normal use of the heat sink, the controller will automatically open the valve fully every two weeks. It will run for 30 seconds per time with the screen displaying \"Ad\", then return to its normal working state again."),
        e::binary("frost_protection", access::STATE_SET, "ON", "OFF").with_description("When the room temperature is lower than 5 °C, the valve opens; when the temperature rises to 8 °C, the valve closes."),
        e::numeric("error", access::STATE).with_description("If NTC is damaged, \"Er\" will be on the TRV display."),
    ],

    extend: [
        tuya::base(#{ force_time_updates: true }),
        tuya::datapoints([
            [2, "preset", #{ lookup: #{ "manual": tuya::enum_(0), "schedule": tuya::enum_(1), "eco": tuya::enum_(2), "comfort": tuya::enum_(3), "antifrost": tuya::enum_(4), "off": tuya::enum_(5) } }],
            [4, "current_heating_setpoint", "divideBy10"],
            [5, "local_temperature", "divideBy10"],
            [6, "battery", "raw"],
            [7, "child_lock", "lockUnlock"],
            [8, "window_detection", "onOff"],
            [14, "open_window", "onOff"],
            [24, "comfort_temperature", "divideBy10"],
            [25, "eco_temperature", "divideBy10"],
            [28, "schedule_monday", #{ schedule_day: 1, transitions: 4 }],
            [29, "schedule_tuesday", #{ schedule_day: 2, transitions: 4 }],
            [30, "schedule_wednesday", #{ schedule_day: 3, transitions: 4 }],
            [31, "schedule_thursday", #{ schedule_day: 4, transitions: 4 }],
            [32, "schedule_friday", #{ schedule_day: 5, transitions: 4 }],
            [33, "schedule_saturday", #{ schedule_day: 6, transitions: 4 }],
            [34, "schedule_sunday", #{ schedule_day: 7, transitions: 4 }],
            [35, "fault_alarm", "errorOrBatteryLow"],
            [36, "frost_protection", "onOff"],
            [39, "scale_protection", "onOff"],
            [47, "local_temperature_calibration", "raw"],
            [49, "system_mode", #{ lookup: #{ "off": tuya::enum_(0), "heat": tuya::enum_(1) } }],
        ]),
    ],
});
