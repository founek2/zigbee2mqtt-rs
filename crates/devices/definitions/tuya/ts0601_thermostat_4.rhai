// Tuya TS0601_thermostat_4 — Thermostatic radiator valve
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_thermostat_4").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_pcdmj88b" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_pcdmj88b" },
    ],
    model: "TS0601_thermostat_4",
    vendor: "Tuya",
    description: "Thermostatic radiator valve",

    exposes: [
        e::child_lock(),
        e::battery(),
        e::battery_low(),
        e::climate().with_setpoint("current_heating_setpoint", 5, 45, 0.5, access::STATE_SET).with_local_temperature(access::STATE, "Current temperature measured on the device").with_preset(["schedule", "holiday", "manual", "comfort", "eco"], "Mode of this device (similar to system_mode)").with_system_mode(["off", "heat"], access::STATE, "Mode of this device").with_local_temperature_calibration(-12, 12, 1, access::STATE_SET),
        tuya::exposes::schedule_all_days(access::STATE_SET, "HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C"),
        e::numeric("holiday_temperature", access::STATE_SET).with_unit("°C").with_description("Holiday temperature").with_value_min(5).with_value_max(45),
        e::numeric("comfort_temperature", access::STATE_SET).with_unit("°C").with_description("Comfort temperature").with_value_min(5).with_value_max(45),
        e::numeric("eco_temperature", access::STATE_SET).with_unit("°C").with_description("Eco temperature").with_value_min(5).with_value_max(45),
        e::binary("scale_protection", access::STATE_SET, "ON", "OFF").with_description("If the heat sink is not fully opened within two weeks or is not used for a long time, the valve will be blocked due to silting up and the heat sink will not be able to be used. To ensure normal use of the heat sink, the controller will automatically open the valve fully every two weeks. It will run for 30 seconds per time with the screen displaying \"Ad\", then return to its normal working state again."),
        e::binary("frost_protection", access::STATE_SET, "ON", "OFF").with_description("When the room temperature is lower than 5 °C, the valve opens; when the temperature rises to 8 °C, the valve closes."),
        e::numeric("error", access::STATE).with_description("If NTC is damaged, \"Er\" will be on the TRV display."),
        e::binary("boost_heating", access::STATE_SET, "ON", "OFF").with_description("Boost Heating: the device will enter the boost heating mode."),
    ],

    extend: [
        tuya::base(#{ force_time_updates: true, time_start: "1970" }),
        tuya::datapoints([
            [2, "preset", #{ lookup: #{ "schedule": tuya::enum_(0), "holiday": tuya::enum_(1), "manual": tuya::enum_(2), "comfort": tuya::enum_(3), "eco": tuya::enum_(4) } }],
            [4, "current_heating_setpoint", "divideBy10"],
            [5, "local_temperature", "divideBy10"],
            [6, "battery", "raw"],
            [7, "child_lock", "lockUnlock"],
            [21, "holiday_temperature", "divideBy10"],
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
            [37, "boost_heating", "onOff"],
            [39, "scale_protection", "onOff"],
            [47, "local_temperature_calibration", "raw"],
            [49, "system_mode", #{ lookup: #{ "off": tuya::enum_(0), "heat": tuya::enum_(1) } }],
        ]),
    ],
});
