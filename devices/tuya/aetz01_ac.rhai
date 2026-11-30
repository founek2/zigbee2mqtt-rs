// Tuya AETZ01_AC — Smart air conditioner
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "AETZ01_AC").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_snfdqllf" },
    ],
    model: "AETZ01_AC",
    vendor: "Tuya",
    description: "Smart air conditioner",

    exposes: [
        e::binary("state", access::STATE_SET, "ON", "OFF").with_description("Turn AC ON/OFF"),
        e::climate().with_local_temperature(access::STATE, "Current temperature measured on the device").with_setpoint("current_heating_setpoint", 16, 30, 1, access::STATE_SET).with_system_mode(["cool", "dry", "fan_only"], access::STATE_SET, "Mode of this device").with_fan_mode(["low", "medium", "high", "auto"], access::STATE_SET, "Mode of the fan").with_swing_mode(["off", "on"], access::STATE_SET, "Swing mode"),
        e::binary("sleep", access::STATE_SET, "ON", "OFF").with_description("Sleep Mode"),
        e::binary("turbo", access::STATE_SET, "ON", "OFF").with_description("Turbo Mode"),
        e::binary("quiet", access::STATE_SET, "ON", "OFF").with_description("Quiet Mode"),
        e::power(),
        e::energy(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff"],
            [30, "swing_mode", "onOff"],
            [2, "current_heating_setpoint", "raw"],
            [3, "local_temperature", "raw"],
            [4, "system_mode", #{ lookup: #{ "cool": tuya::enum_(0), "dry": tuya::enum_(1), "fan_only": tuya::enum_(2) } }],
            [5, "fan_mode", #{ lookup: #{ "low": tuya::enum_(0), "medium": tuya::enum_(1), "high": tuya::enum_(2), "auto": tuya::enum_(3) } }],
            [25, "sleep", "onOff"],
            [102, "turbo", "onOff"],
            [103, "quiet", "onOff"],
            [116, "power", "raw"],
            [117, "energy", "raw"],
        ]),
    ],
});
