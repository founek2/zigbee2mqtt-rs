// Aqara RTCGQ12LM — Motion sensor T1
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.motion.agl02").

device(#{
    zigbee_model: ["lumi.motion.agl02"],
    model: "RTCGQ12LM",
    vendor: "Aqara",
    description: "Motion sensor T1",
    white_label: [#{ vendor: "Yandex", model: "YNDX-00522" }],
    ota: true,

    exposes: [
        e::occupancy(),
        e::illuminance(),
        e::numeric("detection_interval", access::ALL).with_value_min(2).with_value_max(65535).with_unit("s").with_description("Time interval for detecting actions"),
        e::device_temperature(),
        e::battery(),
        e::battery_voltage(),
        e::power_outage_count(false),
    ],

    from_zigbee: [lumi::occupancy_illuminance(), lumi::fz_specific(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }), fz::battery(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } })],
    to_zigbee: [lumi::tz_detection_interval()],

    extend: [quirk_checkin_interval("1_HOUR"), lumi::zigbee_ota()],

    configure: [
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::read("manuSpecificLumi", [0x0102], #{ endpoint: 1, manufacturer_code: lumi::MANUFACTURER_CODE }),
    ],
});
