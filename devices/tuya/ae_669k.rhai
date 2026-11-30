// ACMELEC AE-669K — Compatible with Mitsubishi Electric vrf system
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "AE-669K").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_mul9abs3" },
    ],
    model: "AE-669K",
    vendor: "ACMELEC",
    description: "Compatible with Mitsubishi Electric vrf system",

    exposes: [
        e::binary("state", access::STATE_SET, "ON", "OFF").with_description("Turn the thermostat ON/OFF"),
        e::climate().with_system_mode(["cool", "heat", "fan_only", "dry"], access::STATE_SET, "Mode of this device").with_setpoint("current_heating_setpoint", 16, 32, 1, access::STATE_SET).with_fan_mode(["low", "medium", "high", "auto"], access::STATE_SET, "Mode of the fan").with_local_temperature(access::STATE, "Current temperature measured on the device"),
        e::child_lock(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff"],
            [2, "system_mode", #{ lookup: #{ "cool": tuya::enum_(0), "heat": tuya::enum_(1), "fan_only": tuya::enum_(2), "dry": tuya::enum_(3) } }],
            [16, "current_heating_setpoint", "raw"],
            [28, "fan_mode", #{ lookup: #{ "low": tuya::enum_(0), "medium": tuya::enum_(1), "high": tuya::enum_(2), "auto": tuya::enum_(3) } }],
            [40, "child_lock", "lockUnlock"],
        ]),
    ],
});
