// Tuya TS0601_thermostat_5 — Thermostatic radiator valve
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_thermostat_5").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_p3dbf6qs" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_hvaxb2tc" },
    ],
    model: "TS0601_thermostat_5",
    vendor: "Tuya",
    description: "Thermostatic radiator valve",
    white_label: [
        #{ vendor: "AVATTO", model: "ME167_1", description: "Thermostatic radiator valve", fingerprint: [#{ manufacturer_name: "_TZE200_p3dbf6qs" }] },
        #{ vendor: "AVATTO", model: "TRV06_1b", description: "Thermostatic radiator valve", fingerprint: [#{ manufacturer_name: "_TZE200_hvaxb2tc" }] },
    ],

    exposes: [
        e::child_lock(),
        e::battery_low(),
        e::climate().with_setpoint("current_heating_setpoint", 5, 35, 1, access::STATE_SET).with_local_temperature(access::STATE, "Current temperature measured on the device").with_system_mode(["auto", "heat", "off"], access::STATE_SET, "Mode of this device").with_running_state(["idle", "heat"], access::STATE, "The current running state").with_pi_heating_demand(access::STATE).with_local_temperature_calibration(-20, 20, 1, access::STATE_SET),
        e::text("schedule_monday", access::STATE_SET).with_description("Schedule for monday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
        e::text("schedule_tuesday", access::STATE_SET).with_description("Schedule for tuesday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
        e::text("schedule_wednesday", access::STATE_SET).with_description("Schedule for wednesday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
        e::text("schedule_thursday", access::STATE_SET).with_description("Schedule for thursday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
        e::text("schedule_friday", access::STATE_SET).with_description("Schedule for friday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
        e::text("schedule_saturday", access::STATE_SET).with_description("Schedule for saturday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
        e::text("schedule_sunday", access::STATE_SET).with_description("Schedule for sunday, example: \"HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C\""),
        e::binary("scale_protection", access::STATE_SET, "ON", "OFF").with_description("If the heat sink is not fully opened within two weeks or is not used for a long time, the valve will be blocked due to silting up and the heat sink will not be able to be used. To ensure normal use of the heat sink, the controller will automatically open the valve fully every two weeks. It will run for 30 seconds per time with the screen displaying \"Ad\", then return to its normal working state again."),
        e::binary("frost_protection", access::STATE_SET, "ON", "OFF").with_description("When the room temperature is lower than 5 °C, the valve opens; when the temperature rises to 8 °C, the valve closes."),
        e::numeric("error", access::STATE).with_description("If NTC is damaged, \"Er\" will be on the TRV display."),
    ],

    extend: [
        tuya::base(#{ time_start: "2000" }),
        tuya::datapoints([
            [2, "system_mode", #{ lookup: #{ "auto": tuya::enum_(0), "heat": tuya::enum_(1), "off": tuya::enum_(2) } }],
            [3, "running_state", #{ lookup: #{ "heat": tuya::enum_(0), "idle": tuya::enum_(1) } }],
            [4, "current_heating_setpoint", "divideBy10"],
            [5, "local_temperature", "divideBy10"],
            [7, "child_lock", "lockUnlock"],
            [28, "schedule_wednesday", #{ schedule_day: 1, transitions: 6 }],
            [29, "schedule_thursday", #{ schedule_day: 2, transitions: 6 }],
            [30, "schedule_friday", #{ schedule_day: 3, transitions: 6 }],
            [31, "schedule_saturday", #{ schedule_day: 4, transitions: 6 }],
            [32, "schedule_sunday", #{ schedule_day: 5, transitions: 6 }],
            [33, "schedule_monday", #{ schedule_day: 6, transitions: 6 }],
            [34, "schedule_tuesday", #{ schedule_day: 7, transitions: 6 }],
            [35, (), "errorOrBatteryLow"],
            [36, "frost_protection", "onOff"],
            [39, "scale_protection", "onOff"],
            [47, "local_temperature_calibration", "raw"],
            [101, "pi_heating_demand", "raw"],
        ]),
    ],
});
