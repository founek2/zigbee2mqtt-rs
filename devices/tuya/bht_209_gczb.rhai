// Beca BHT-209-GCZB — Battery Zigbee thermostat with dry contact for boiler control
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "BHT-209-GCZB").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_4cgmagba" },
    ],
    model: "BHT-209-GCZB",
    vendor: "Beca",
    description: "Battery Zigbee thermostat with dry contact for boiler control",

    exposes: [
        e::binary("state", access::STATE_SET, "ON", "OFF").with_description("Turn the thermostat on/off"),
        e::child_lock(),
        e::climate().with_local_temperature(access::STATE, "Current temperature measured on the device").with_setpoint("current_heating_setpoint", 5, 45, 0.5, access::STATE_SET).with_local_temperature_calibration(-9, 9, 1, access::STATE_SET).with_system_mode(["heat"], access::STATE, "Mode of this device").with_running_state(["idle", "heat"], access::STATE, "The current running state"),
        e::numeric("max_temperature_limit", access::STATE_SET).with_unit("°C").with_description("Maximum temperature limit. Cuts the thermostat out regardless of air temperature if the external floor sensor exceeds this temperature. Only used by the thermostat when in AL sensor mode.").with_value_min(35).with_value_max(45).with_value_step(1),
        e::numeric("deadzone_temperature", access::STATE_SET).with_unit("°C").with_description("The delta between local_temperature and current_heating_setpoint to trigger heating").with_value_min(1).with_value_max(5).with_value_step(1),
        e::binary("heating_mode", access::STATE_SET, "ON", "OFF").with_description("ON = heating, OFF = cooling. Must stay ON for boiler control"),
    ],

    extend: [
        tuya::base(#{ force_time_updates: true, time_start: "1970" }),
        tuya::datapoints([
            [1, "state", "onOff"],
            [16, "current_heating_setpoint", "divideBy10"],
            [18, "deadzone_temperature", "raw"],
            [24, "local_temperature", "divideBy10"],
            [27, "local_temperature_calibration", "raw"],
            [34, "max_temperature_limit", "raw"],
            [36, "running_state", #{ lookup: #{ "idle": 1, "heat": 0 } }],
            [40, "child_lock", "lockUnlock"],
            [104, "heating_mode", #{ lookup: #{ "ON": true, "OFF": false } }],
        ]),
    ],
});
