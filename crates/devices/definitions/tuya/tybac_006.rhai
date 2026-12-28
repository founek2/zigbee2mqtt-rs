// Tuya TYBAC-006 — Wall-mount thermostat for 2-pipe fan-coil unit
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TYBAC-006").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_mpbki2zm" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_qujphad5" },
    ],
    model: "TYBAC-006",
    vendor: "Tuya",
    description: "Wall-mount thermostat for 2-pipe fan-coil unit",
    publish_duplicate_transaction: true,

    options: [
        e::enum_("control_sequence_of_operation", access::SET, ["cooling_only", "cooling_and_heating_4-pipes"]).with_description("Operating environment of the thermostat"),
        e::binary("expose_device_state", access::SET, true, false).with_description("Expose device power state as a separate property when enabled."),
    ],

    exposes: |device, options| {
        let exposes = [
            e::climate().with_local_temperature(access::STATE, "Current temperature measured on the device").with_setpoint("current_heating_setpoint", 5, 35, 0.5, access::STATE_SET).with_system_mode(["off", "cool", "heat", "fan_only"], access::STATE_SET, "Mode of this device").with_fan_mode(["low", "medium", "high", "auto"], access::STATE_SET, "Mode of the fan").with_local_temperature_calibration(-9, 9, 0.5, access::STATE_SET),
            e::child_lock(),
            e::numeric("min_temperature", access::STATE_SET).with_unit("°C").with_description("Minimum temperature").with_value_min(5).with_value_max(15),
            e::numeric("max_temperature", access::STATE_SET).with_unit("°C").with_description("Maximum temperature").with_value_min(15).with_value_max(45),
            e::binary("eco_mode", access::STATE_SET, "ON", "OFF").with_description("ECO mode ON/OFF"),
            e::numeric("max_temperature_limit", access::STATE_SET).with_unit("°C").with_description("ECO Heating energy-saving temperature (default: 20 ºC)").with_value_min(15).with_value_max(30),
            e::numeric("min_temperature_limit", access::STATE_SET).with_unit("°C").with_description("ECO Cooling energy-saving temperature (default: 26 ºC)").with_value_min(15).with_value_max(30),
            e::numeric("deadzone_temperature", access::STATE_SET).with_unit("°C").with_description("The delta between local_temperature and current_heating_setpoint to trigger Heat").with_value_min(0).with_value_max(5).with_value_step(1),
            e::binary("valve", access::STATE, "OPEN", "CLOSE").with_description("3-Way Valve State"),
            e::binary("manual_mode", access::STATE_SET, "ON", "OFF").with_description("Manual = ON or Schedule = OFF"),
            tuya::exposes::schedule_all_days(access::STATE_SET, "HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C HH:MM/C"),
        ];
        if options.expose_device_state == true {
            exposes.insert(0, e::binary("state", access::STATE_SET, "ON", "OFF").with_description("Turn the thermostat ON or OFF"));
        }
        exposes
    },

    extend: [
        tuya::base(#{ force_time_updates: true, time_start: "1970" }),
        tuya::datapoints([
            [1, "state", #{ power_state: "cool" }],
            [2, "system_mode", #{ powered_mode: ["cool", "heat", "fan_only"] }],
            [4, "eco_mode", "onOff"],
            [16, "current_heating_setpoint", "divideBy10"],
            [19, "max_temperature", "divideBy10"],
            [24, "local_temperature", "divideBy10"],
            [26, "min_temperature", "divideBy10"],
            [27, "local_temperature_calibration", "localTemperatureCalibration"],
            [28, "fan_mode", #{ lookup: #{ "low": tuya::enum_(0), "medium": tuya::enum_(1), "high": tuya::enum_(2), "auto": tuya::enum_(3) } }],
            [36, "valve", #{ lookup: #{ "OPEN": 0, "CLOSE": 1 } }],
            [40, "child_lock", "lockUnlock"],
            [103, "deadzone_temperature", "raw"],
            [104, "min_temperature_limit", "divideBy10"],
            [105, "max_temperature_limit", "divideBy10"],
            [106, "schedule_sunday", #{ schedule_day: 7, transitions: 4 }],
            [107, "schedule_saturday", #{ schedule_day: 6, transitions: 4 }],
            [108, "schedule_friday", #{ schedule_day: 5, transitions: 4 }],
            [109, "schedule_thursday", #{ schedule_day: 4, transitions: 4 }],
            [110, "schedule_wednesday", #{ schedule_day: 3, transitions: 4 }],
            [111, "schedule_tuesday", #{ schedule_day: 2, transitions: 4 }],
            [112, "schedule_monday", #{ schedule_day: 1, transitions: 4 }],
            [101, "manual_mode", "onOff"],
        ]),
    ],
});
