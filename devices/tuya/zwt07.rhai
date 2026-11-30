// Tuya ZWT07 — Wall-mount thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZWT07").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_g9a3awaj" },
    ],
    model: "ZWT07",
    vendor: "Tuya",
    description: "Wall-mount thermostat",

    exposes: [
        e::climate().with_setpoint("current_heating_setpoint", 5, 60, 0.5, access::STATE_SET).with_system_mode(["off", "heat"], access::STATE_SET, "Mode of this device").with_running_state(["idle", "heat"], access::STATE, "The current running state").with_preset(["manual", "program"], "Mode of this device (similar to system_mode)").with_local_temperature(access::STATE_GET, "Current temperature measured on the device"),
        e::binary("frost", access::STATE_SET, "ON", "OFF").with_description("Antifreeze function"),
    ],

    extend: [
        tuya::base(#{ time_start: "2000" }),
        tuya::datapoints([
            [1, "system_mode", #{ lookup: #{ "heat": true, "off": false } }],
            [2, "preset", #{ lookup: #{ "manual": tuya::enum_(1), "program": tuya::enum_(0) } }],
            [36, "running_state", #{ lookup: #{ "heat": 1, "idle": 0 } }],
            [16, "current_heating_setpoint", "divideBy10"],
            [24, "local_temperature", "divideBy10"],
            [10, "frost", "onOff"],
        ]),
    ],
});
