// Tuya XZ-AKT101 — Intelligent air conditioning wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "XZ-AKT101").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_1drr8tab" },
    ],
    model: "XZ-AKT101",
    vendor: "Tuya",
    description: "Intelligent air conditioning wall switch",
    ota: true,

    exposes: [
        e::binary("air_switch", access::STATE_SET, true, false),
        e::child_lock(),
        e::climate().with_local_temperature(access::STATE, "Current temperature measured on the device").with_setpoint("current_heating_setpoint", 20, 30, 0.5, access::STATE_SET).with_system_mode(["cool", "heat", "fan_only"], access::STATE_SET, "Only for Homeassistant").with_fan_mode(["low", "medium", "high", "auto"], access::ALL, "Mode of the fan"),
        e::numeric("boost_time", access::STATE_SET).with_unit("H").with_description("Boost running time. Minimum 0 - maximum 24 hours").with_category("config").with_value_min(0).with_value_max(24).with_value_step(0.5),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "air_switch", "raw"],
            [2, "system_mode", #{ lookup: #{ "heat": tuya::enum_(1), "cool": tuya::enum_(0), "fan_only": tuya::enum_(2) } }],
            [28, "fan_mode", #{ lookup: #{ "low": tuya::enum_(0), "medium": tuya::enum_(1), "high": tuya::enum_(2), "auto": tuya::enum_(3) } }],
            [16, "current_heating_setpoint", "divideBy10"],
            [24, "local_temperature", "divideBy10"],
            [40, "child_lock", "lockUnlock"],
            [101, "boost_time", "divideBy10"],
        ]),
    ],
});
