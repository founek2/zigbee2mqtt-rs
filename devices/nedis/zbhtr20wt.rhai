// Nedis ZBHTR20WT — Thermostat radiator valve
// Port of the zigbee-herdsman-converters definition (src/devices/nedis.ts, "ZBHTR20WT").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ne4pikwm" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_ne4pikwm" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_hcs66axl" },
    ],
    model: "ZBHTR20WT",
    vendor: "Nedis",
    description: "Thermostat radiator valve",

    exposes: [
        e::battery_low(),
        e::child_lock(),
        e::binary("open_window", access::STATE_SET, "ON", "OFF").with_description("Enables/disables the status on the device"),
        e::climate().with_local_temperature_calibration(-6, 6, 1, access::STATE_SET).with_running_state(["idle", "heat"], access::STATE, "The current running state").with_system_mode(["off", "heat"], access::STATE_SET, "Mode of this device").with_local_temperature(access::STATE, "Current temperature measured on the device").with_setpoint("current_heating_setpoint", 5, 30, 0.5, access::STATE_SET),
        e::binary("frost_protection", access::STATE_SET, "ON", "OFF").with_description("This function prevents freezing of the radiator. It automatically switches on the thermostat between 5°C and 8°C."),
        e::binary("schedule_mode", access::STATE_SET, "ON", "OFF").with_description("Should the device be on the heating schedule"),
        e::binary("scale_protection", access::STATE_SET, "ON", "OFF").with_description("The radiator can scale and become clogged if the valve is not opened regularly. This function opens the valve for 30 seconds every two weeks. The display shows “Rd” during this procedure."),
        e::binary("leave_home", access::STATE_SET, "ON", "OFF").with_description("Temperature drops to 16°C when activated and restores when off"),
        e::numeric("error_status", access::STATE).with_description("Error status"),
    ],

    extend: [
        tuya::base(#{ time_start: "1970" }),
        tuya::datapoints([
            [3, "running_state", #{ lookup: #{ "heat": tuya::enum_(1), "idle": tuya::enum_(0) } }],
            [8, "open_window", "onOff"],
            [10, "frost_protection", "onOff"],
            [27, "local_temperature_calibration", "raw"],
            [40, "child_lock", "lockUnlock"],
            [101, "system_mode", #{ lookup: #{ "heat": true, "off": false } }],
            [102, "local_temperature", "divideBy10"],
            [103, "current_heating_setpoint", "divideBy10"],
            [105, "battery_low", "trueFalse1"],
            [106, "leave_home", "onOff"],
            [108, "schedule_mode", "onOff"],
            [130, "scale_protection", "onOff"],
        ]),
    ],
});
