// Aqara RTCGQ13LM — High precision motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.motion.agl04").

device(#{
    zigbee_model: ["lumi.motion.agl04"],
    model: "RTCGQ13LM",
    vendor: "Aqara",
    description: "High precision motion sensor",
    ota: true,

    exposes: [
        e::occupancy(),
        e::enum_("motion_sensitivity", access::ALL, ["low", "medium", "high"]),
        e::numeric("detection_interval", access::ALL).with_value_min(2).with_value_max(65535).with_unit("s").with_description("Time interval for detecting actions"),
        e::device_temperature(),
        e::battery(),
        e::battery_voltage(),
        e::power_outage_count(false),
    ],

    from_zigbee: [lumi::occupancy(), lumi::fz_specific(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }), fz::battery(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } })],
    to_zigbee: [lumi::tz_detection_interval(), lumi::tz_motion_sensitivity()],

    extend: [quirk_checkin_interval("1_HOUR"), lumi::zigbee_ota()],

    configure: [
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::read("manuSpecificLumi", [0x0102], #{ endpoint: 1, manufacturer_code: lumi::MANUFACTURER_CODE }),
        zcl::read("manuSpecificLumi", [0x010c], #{ endpoint: 1, manufacturer_code: lumi::MANUFACTURER_CODE }),
    ],
});
