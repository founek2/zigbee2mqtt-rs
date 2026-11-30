// ENGO E25-230 — Smart thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/engo.ts, "E25-230").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_cmyc8g5i" },
    ],
    model: "E25-230",
    vendor: "ENGO",
    description: "Smart thermostat",

    exposes: [
        e::binary("state", access::STATE_SET, "ON", "OFF").with_description("Turn the thermostat ON/OFF"),
        e::climate().with_system_mode(["heat", "cool"], access::STATE_SET, "Mode of this device").with_setpoint("current_heating_setpoint", 5, 35, 0.5, access::STATE_SET).with_local_temperature(access::STATE, "Current temperature measured on the device").with_local_temperature_calibration(-3.5, 3.5, 0.5, access::STATE_SET).with_running_state(["idle", "heat", "cool"], access::STATE, "The current running state").with_preset(["Manual", "Frost"], "Mode of this device (similar to system_mode)"),
        e::enum_("control_algorithm", access::STATE_SET, ["TPI_UFH", "TPI_RAD", "TPI_ELE", "HIS_04", "HIS_08", "HIS_12", "HIS_16", "HIS_20", "HIS_30", "HIS_40"]).with_description("Sets the control algorithim of the thermostat"),
        e::numeric("max_temperature", access::STATE_SET).with_unit("°C").with_description("Maximum temperature").with_value_min(5).with_value_max(45),
        e::numeric("min_temperature", access::STATE_SET).with_unit("°C").with_description("Minimum temperature").with_value_min(5).with_value_max(45),
        e::child_lock(),
        e::binary("valve_protection", access::STATE_SET, "ON", "OFF").with_label("Valve Protection").with_description("Prevents valve blockage during long periods of inactivity."),
        e::enum_("relay_mode", access::STATE_SET, ["NO", "NC", "OFF"]).with_description("Sets the internal relay function"),
        e::numeric("backlight", access::STATE_SET).with_unit("%").with_description("Set the backlight brightness of the thermostat.").with_value_min(0).with_value_max(100).with_value_step(10),
        e::numeric("frost_set", access::STATE_SET).with_unit("°C").with_description("Set the frost protection temperature.").with_value_min(5).with_value_max(17).with_value_step(0.5),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff"],
            [2, "system_mode", #{ lookup: #{ "heat": tuya::enum_(0), "cool": tuya::enum_(1) } }],
            [3, "running_state", #{ lookup: #{ "heat": tuya::enum_(2), "cool": tuya::enum_(3), "idle": tuya::enum_(4), "idle_c": tuya::enum_(5) } }],
            [16, "current_heating_setpoint", "divideBy10"],
            [19, "max_temperature", "divideBy10"],
            [24, "local_temperature", "divideBy10"],
            [26, "min_temperature", "divideBy10"],
            [27, "local_temperature_calibration", "divideBy10"],
            [40, "child_lock", "lockUnlock"],
            [44, "backlight", "raw"],
            [58, "preset", #{ lookup: #{ "Manual": tuya::enum_(0), "Frost": tuya::enum_(3) } }],
            [101, "control_algorithm", #{ lookup: #{ "TPI_UFH": tuya::enum_(0), "TPI_RAD": tuya::enum_(1), "TPI_ELE": tuya::enum_(2), "HIS_04": tuya::enum_(3), "HIS_08": tuya::enum_(4), "HIS_12": tuya::enum_(5), "HIS_16": tuya::enum_(6), "HIS_20": tuya::enum_(8), "HIS_30": tuya::enum_(9), "HIS_40": tuya::enum_(10) } }],
            [106, "frost_set", "divideBy10"],
            [107, "valve_protection", "onOff"],
            [108, "relay_mode", #{ lookup: #{ "NO": tuya::enum_(0), "NC": tuya::enum_(1), "OFF": tuya::enum_(2) } }],
        ]),
    ],
});
