// Aqara RTCGQ14LM — Motion sensor P1
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.motion.ac02").

device(#{
    zigbee_model: ["lumi.motion.ac02"],
    model: "RTCGQ14LM",
    vendor: "Aqara",
    description: "Motion sensor P1",
    white_label: [#{ vendor: "Aqara", model: "MS-S02" }],
    ota: true,

    exposes: [
        e::occupancy(),
        e::illuminance(),
        e::motion_sensitivity_select(["low", "medium", "high"])
            .with_description("Select motion sensitivity to use. Press pairing button right before changing this otherwise it will fail."),
        e::detection_interval()
            .with_description("Time interval between action detection. Press pairing button right before changing this otherwise it will fail."),
        e::trigger_indicator()
            .with_description("When this option is enabled then blue LED will blink once when motion is detected. Press pairing button right before changing this otherwise it will fail."),
        e::device_temperature(),
        e::battery(),
        e::battery_voltage(),
    ],

    from_zigbee: [lumi::occupancy_illuminance(), lumi::fz_specific(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }), fz::battery(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } })],
    to_zigbee: [lumi::tz_detection_interval(), lumi::tz_motion_sensitivity(), lumi::tz_trigger_indicator()],

    extend: [quirk_checkin_interval("1_HOUR"), lumi::zigbee_ota()],

    configure: [
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::read("manuSpecificLumi", [0x0102], #{ endpoint: 1, manufacturer_code: lumi::MANUFACTURER_CODE }),
        zcl::read("manuSpecificLumi", [0x010c], #{ endpoint: 1, manufacturer_code: lumi::MANUFACTURER_CODE }),
        zcl::read("manuSpecificLumi", [0x0152], #{ endpoint: 1, manufacturer_code: lumi::MANUFACTURER_CODE }),
    ],
});
