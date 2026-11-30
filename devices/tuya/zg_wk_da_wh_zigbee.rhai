// Tuya ZG-WK-DA-Wh-Zigbee — Wall thermostat with humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZG-WK-DA-Wh-Zigbee").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_atdqo4nj" },
    ],
    model: "ZG-WK-DA-Wh-Zigbee",
    vendor: "Tuya",
    description: "Wall thermostat with humidity sensor",

    exposes: [
        e::humidity(),
        e::child_lock(),
        e::climate().with_system_mode(["off", "heat"], access::STATE_SET, "Mode of this device").with_preset(["manual", "auto"], "Mode of this device (similar to system_mode)").with_setpoint("current_heating_setpoint", 5, 35, 0.5, access::STATE_SET).with_running_state(["idle", "heat"], access::STATE, "The current running state").with_local_temperature(access::STATE, "Current temperature measured on the device").with_local_temperature_calibration(-9, 9, 1, access::STATE_SET),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "system_mode", #{ lookup: #{ "heat": true, "off": false } }],
            [2, "current_heating_setpoint", "divideBy10"],
            [3, "local_temperature", "divideBy10"],
            [4, "preset", #{ lookup: #{ "manual": 0, "auto": 1 } }],
            [9, "child_lock", "lockUnlock"],
            [19, "local_temperature_calibration", #{ divide_by: 1 }],
            [102, "running_state", #{ lookup: #{ "heat": 0, "idle": 1 } }],
        ]),
    ],
});
