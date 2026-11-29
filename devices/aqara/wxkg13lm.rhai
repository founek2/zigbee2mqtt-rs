// Aqara WXKG13LM — Wireless mini switch T1
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.remote.b1acn02").

device(#{
    zigbee_model: ["lumi.remote.b1acn02"],
    model: "WXKG13LM",
    vendor: "Aqara",
    description: "Wireless mini switch T1",
    white_label: [
        #{ vendor: "Aqara", model: "WB-R02D" },
        #{ vendor: "Yandex", model: "YNDX-00524" },
    ],
    ota: true,

    exposes: [e::battery(), e::battery_voltage(), e::action(["single", "double", "triple", "quadruple", "quintuple", "hold", "release", "many"])],

    from_zigbee: [fz::battery(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }), lumi::action_multistate(), lumi::fz_specific(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } })],

    extend: [quirk_checkin_interval("1_HOUR"), lumi::zigbee_ota()],

    configure: [
        // "event" mode
        zcl::write("manuSpecificLumi", 0x0009, "uint8", 1, #{ endpoint: 1, manufacturer_code: lumi::MANUFACTURER_CODE, disable_response: true }),
    ],
});
