// Nous E4 — Water Leakage Sensor)
// Port of the zigbee-herdsman-converters definition "TS0207_water_leak_detector" (src/devices/tuya.ts); E4 is its
// whitelabel identified by the manufacturer name `tuya.whitelabel("Nous", "E4", ..., ["_TZ3000_0s9gukzt"])`.

device(#{
    fingerprint: [#{ model_id: "TS0207", manufacturer_name: "_TZ3000_0s9gukzt" }],
    model: "E4",
    vendor: "Nous",
    description: "Water Leakage Sensor)",
    from_zigbee: [fz::ias_water_leak_alarm_1(), fz::battery()],
    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
    exposes: [
        e::binary("water_leak", access::STATE, true, false).with_description("Indicates whether the device detected a water leak"),
        e::binary("battery_low", access::STATE, true, false).with_description("Indicates if the battery of this device is almost empty").with_category("diagnostic"),
        e::numeric("battery", access::STATE).with_unit("%").with_value_min(0).with_value_max(100).with_description("Remaining battery in %, can take up to 24 hours before reported").with_category("diagnostic"),
        e::binary("tamper", access::STATE, true, false).with_description("Indicates whether the device is tampered"),
    ],
});
