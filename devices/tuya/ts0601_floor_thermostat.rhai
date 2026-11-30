// Tuya TS0601_floor_thermostat — Zigbee thermostat for electric floors
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_floor_thermostat").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_edl8pz1k" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_edl8pz1k" },
    ],
    model: "TS0601_floor_thermostat",
    vendor: "Tuya",
    description: "Zigbee thermostat for electric floors",
    white_label: [
        #{ vendor: "ELECTSMART", model: "EST-120Z" },
    ],

    exposes: [
        e::climate().with_system_mode(["off", "heat"], access::STATE_SET, "Mode of this device").with_preset(["manual", "auto"], "Mode of this device (similar to system_mode)").with_running_state(["idle", "heat"], access::STATE, "The current running state").with_setpoint("current_heating_setpoint", 5, 35, 0.5, access::STATE_SET).with_local_temperature(access::STATE, "Current temperature measured on the device").with_local_temperature_calibration(-9, 9, 0.1, access::STATE_SET).with_description("Calibration floor temperature sensor"),
        e::numeric("deadzone_temperature", access::STATE_SET).with_unit("°C").with_description("Floor temperature").with_value_min(0).with_value_max(5).with_value_step(1),
        e::child_lock(),
        e::text("schedule_monday", access::STATE_SET).with_description("Schedule for monday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
        e::text("schedule_tuesday", access::STATE_SET).with_description("Schedule for tuesday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
        e::text("schedule_wednesday", access::STATE_SET).with_description("Schedule for wednesday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
        e::text("schedule_thursday", access::STATE_SET).with_description("Schedule for thursday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
        e::text("schedule_friday", access::STATE_SET).with_description("Schedule for friday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
        e::text("schedule_saturday", access::STATE_SET).with_description("Schedule for saturday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
        e::text("schedule_sunday", access::STATE_SET).with_description("Schedule for sunday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
    ],

    extend: [
        tuya::base(#{ time_start: "1970" }),
        tuya::datapoints([
            [1, "system_mode", #{ lookup: #{ "heat": true, "off": false } }],
            [2, "preset", #{ tv02_preset: true }],
            [16, "current_heating_setpoint", "divideBy10"],
            [24, "device_temperature", "divideBy10"],
            [27, "local_temperature_calibration", "raw"],
            [36, "running_state", #{ lookup: #{ "heat": tuya::enum_(0), "idle": tuya::enum_(1) } }],
            [40, "child_lock", "lockUnlock"],
            [102, "local_temperature", "divideBy10"],
            [103, "deadzone_temperature", "raw"],
            [110, "schedule_monday", "thermostatScheduleDayMultiDP"],
            [109, "schedule_tuesday", "thermostatScheduleDayMultiDP"],
            [108, "schedule_wednesday", "thermostatScheduleDayMultiDP"],
            [107, "schedule_thursday", "thermostatScheduleDayMultiDP"],
            [106, "schedule_friday", "thermostatScheduleDayMultiDP"],
            [105, "schedule_saturday", "thermostatScheduleDayMultiDP"],
            [101, "schedule_sunday", "thermostatScheduleDayMultiDP"],
        ]),
    ],
});
