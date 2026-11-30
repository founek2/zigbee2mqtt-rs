// Tuya TS0601_thermostat_2 — Thermostat radiator valve
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_thermostat_2").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_0hg58wyk" },
    ],
    model: "TS0601_thermostat_2",
    vendor: "Tuya",
    description: "Thermostat radiator valve",
    white_label: [
        #{ vendor: "S366", model: "Cloud Even" },
    ],

    exposes: [
        e::battery_low(),
        e::child_lock(),
        e::binary("open_window", access::STATE_SET, "ON", "OFF").with_description("Enables/disables the status on the device"),
        e::binary("frost_protection", access::STATE_SET, "ON", "OFF").with_description("When Anti-Freezing function is activated, the temperature in the house is kept at 8 °C."),
        e::numeric("error_status", access::STATE).with_description("Error status"),
        e::climate().with_system_mode(["off", "heat"], access::STATE_SET, "Mode of this device").with_preset(["manual", "holiday", "program"], "Mode of this device (similar to system_mode)").with_local_temperature_calibration(-5, 5, 0.1, access::STATE_SET).with_local_temperature(access::STATE, "Current temperature measured on the device").with_setpoint("current_heating_setpoint", 5, 30, 0.5, access::STATE_SET),
        e::text("schedule_monday", access::STATE_SET).with_description("Schedule for monday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
        e::text("schedule_tuesday", access::STATE_SET).with_description("Schedule for tuesday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
        e::text("schedule_wednesday", access::STATE_SET).with_description("Schedule for wednesday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
        e::text("schedule_thursday", access::STATE_SET).with_description("Schedule for thursday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
        e::text("schedule_friday", access::STATE_SET).with_description("Schedule for friday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
        e::text("schedule_saturday", access::STATE_SET).with_description("Schedule for saturday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
        e::text("schedule_sunday", access::STATE_SET).with_description("Schedule for sunday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
    ],

    extend: [
        tuya::base(#{ force_time_updates: true, time_start: "1970" }),
        tuya::datapoints([
            [1, "system_mode", #{ lookup: #{ "heat": true, "off": false } }],
            [2, "preset", #{ lookup: #{ "manual": tuya::enum_(0), "holiday": tuya::enum_(1), "program": tuya::enum_(2) } }],
            [3, (), ()],
            [8, "open_window", "onOff"],
            [10, "frost_protection", "onOff"],
            [16, "current_heating_setpoint", "divideBy10"],
            [24, "local_temperature", "divideBy10"],
            [27, "local_temperature_calibration", "divideBy10"],
            [35, "battery_low", "trueFalse0"],
            [40, "child_lock", "lockUnlock"],
            [45, "error_status", "raw"],
            [101, "schedule_monday", "thermostatScheduleDayMultiDP"],
            [102, "schedule_tuesday", "thermostatScheduleDayMultiDP"],
            [103, "schedule_wednesday", "thermostatScheduleDayMultiDP"],
            [104, "schedule_thursday", "thermostatScheduleDayMultiDP"],
            [105, "schedule_friday", "thermostatScheduleDayMultiDP"],
            [106, "schedule_saturday", "thermostatScheduleDayMultiDP"],
            [107, "schedule_sunday", "thermostatScheduleDayMultiDP"],
        ]),
    ],
});
