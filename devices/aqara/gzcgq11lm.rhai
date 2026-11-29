// Aqara GZCGQ11LM — Light sensor T1
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.sen_ill.agl01").

device(#{
    zigbee_model: ["lumi.sen_ill.agl01"],
    model: "GZCGQ11LM",
    vendor: "Aqara",
    description: "Light sensor T1",
    ota: true,

    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::numeric("detection_period", access::ALL).with_value_min(1).with_value_max(59).with_unit("s")
            .with_description("Time interval in seconds to report after light changes"),
    ],

    from_zigbee: [fz::battery(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }), lumi::fz_specific(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } })],
    to_zigbee: [lumi::tz_detection_period()],

    extend: [
        quirk_checkin_interval("1_HOUR"),
        lumi::zigbee_ota(),
        illuminance(#{ reporting: false }),
        identify(#{ is_sleepy: true }),
    ],

    configure: [
        zcl::write("manuSpecificLumi", 0x0009, "uint8", 1, #{ endpoint: 1, manufacturer_code: lumi::MANUFACTURER_CODE, disable_response: true }),
        zcl::read("manuSpecificLumi", [0x0000], #{ endpoint: 1, manufacturer_code: lumi::MANUFACTURER_CODE }),
    ],
});
