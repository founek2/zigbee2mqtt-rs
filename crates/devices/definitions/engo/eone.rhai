// ENGO EONE — Smart thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/engo.ts, "EONE").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_djurk6p5" },
    ],
    model: "EONE",
    vendor: "ENGO",
    description: "Smart thermostat",

    options: [
        e::binary("expose_device_state", access::SET, true, false).with_description("Expose device power state as a separate property when enabled."),
    ],

    exposes: |device, options| {
        let exposes = [
            e::climate().with_setpoint("current_heating_setpoint", 5, 45, 0.5, access::STATE_SET).with_local_temperature(access::STATE, "Current temperature measured on the device").with_local_temperature_calibration(-3.5, 3.5, 0.5, access::STATE_SET).with_system_mode(["off", "heat", "cool"], access::STATE_SET, "Mode of this device").with_running_state(["idle", "heat", "cool"], access::STATE, "The current running state").with_preset(["manual", "schedule", "holiday", "temporary", "occupancy_off", "frost"], "Mode of this device (similar to system_mode)"),
            e::numeric("max_temperature", access::STATE_SET).with_unit("°C").with_description("Maximum temperature").with_value_min(5).with_value_max(45),
            e::numeric("min_temperature", access::STATE_SET).with_unit("°C").with_description("Minimum temperature").with_value_min(5).with_value_max(45),
            e::humidity(),
            e::battery(),
            e::child_lock(),
            e::enum_("sensor_choose", access::STATE_SET, ["internal", "floor", "external", "occupancy"]).with_description("Temperature input source"),
            e::numeric("brightness", access::STATE_SET).with_unit("%").with_value_min(10).with_value_max(100).with_value_step(10),
            e::enum_("control_algorithm", access::STATE_SET, ["TPI_UFH", "TPI_RAD", "TPI_ELE", "HIS_02", "HIS_04", "HIS_06", "HIS_08", "HIS_10", "HIS_20", "HIS_30", "HIS_40"]).with_description("Control algorithm used to regulate temperature"),
            e::numeric("frost_set", access::STATE_SET).with_unit("°C").with_description("Frost protection setpoint").with_value_min(5).with_value_max(17).with_value_step(0.5),
            e::numeric("holiday_temp_set", access::STATE_SET).with_unit("°C").with_description("Target temperature during holiday mode").with_value_min(5).with_value_max(45).with_value_step(0.5),
            e::numeric("holiday_days_set", access::STATE_SET).with_unit("day").with_description("Number of days for holiday").with_value_min(1).with_value_max(30).with_value_step(1),
            e::binary("valve_protection", access::STATE_SET, "ON", "OFF").with_label("Valve Protection").with_description("Prevents valve blockage during long periods of inactivity."),
            e::enum_("warm_floor", access::STATE_SET, ["OFF", "7_min", "11_min", "15_min", "19_min", "23_min"]).with_description("Automatically warms the floor every 60 minutes."),
            e::enum_("sensor_error", access::STATE, ["Normal", "E1", "E2"]).with_description("Sensor error indicator."),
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
            [1, "state", #{ power_state: "heat" }],
            [2, "system_mode", #{ powered_mode: ["heat", "cool"], fallback: "heat" }],
            [3, "running_state", #{ lookup: #{ "heat": tuya::enum_(1), "cool": tuya::enum_(3) }, fallback: "idle" }],
            [16, "current_heating_setpoint", "divideBy10"],
            [19, "max_temperature", "divideBy10"],
            [24, "local_temperature", "divideBy10"],
            [26, "min_temperature", "divideBy10"],
            [27, "local_temperature_calibration", "raw"],
            [32, "holiday_temp_set", "divideBy10"],
            [33, "holiday_days_set", "raw"],
            [34, "humidity", "raw"],
            [35, "battery", "raw"],
            [40, "child_lock", "lockUnlock"],
            [43, "sensor_choose", #{ lookup: #{ "internal": tuya::enum_(0), "floor": tuya::enum_(1), "external": tuya::enum_(2), "occupancy": tuya::enum_(3) } }],
            [44, "brightness", "raw"],
            [58, "preset", #{ lookup: #{ "manual": tuya::enum_(0), "schedule": tuya::enum_(1), "holiday": tuya::enum_(2), "temporary": tuya::enum_(3), "occupancy_off": tuya::enum_(4), "frost": tuya::enum_(5) }, fallback: "manual" }],
            [101, "control_algorithm", #{ lookup: #{ "TPI_UFH": tuya::enum_(0), "TPI_RAD": tuya::enum_(1), "TPI_ELE": tuya::enum_(2), "HIS_02": tuya::enum_(3), "HIS_04": tuya::enum_(4), "HIS_06": tuya::enum_(5), "HIS_08": tuya::enum_(6), "HIS_10": tuya::enum_(7), "HIS_20": tuya::enum_(8), "HIS_30": tuya::enum_(9), "HIS_40": tuya::enum_(10) } }],
            [106, "frost_set", "divideBy10"],
            [107, "valve_protection", "onOff"],
            [109, "schedule_monday", #{ schedule_day: 0, transitions: 6 }],
            [110, "schedule_tuesday", #{ schedule_day: 0, transitions: 6 }],
            [111, "schedule_wednesday", #{ schedule_day: 0, transitions: 6 }],
            [112, "schedule_thursday", #{ schedule_day: 0, transitions: 6 }],
            [113, "schedule_friday", #{ schedule_day: 0, transitions: 6 }],
            [114, "schedule_saturday", #{ schedule_day: 0, transitions: 6 }],
            [115, "schedule_sunday", #{ schedule_day: 0, transitions: 6 }],
            [118, "warm_floor", #{ lookup: #{ "OFF": tuya::enum_(0), "7_min": tuya::enum_(1), "11_min": tuya::enum_(2), "15_min": tuya::enum_(3), "19_min": tuya::enum_(4), "23_min": tuya::enum_(5) } }],
            [120, "sensor_error", #{ lookup: #{ "Normal": tuya::enum_(0), "E1": tuya::enum_(1), "E2": tuya::enum_(2) } }],
        ]),
    ],
});
