// Aqara WXKG21LM — Wireless remote switch H1M (single rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.remote.acn008").

device(#{
    zigbee_model: ["lumi.remote.acn008"],
    model: "WXKG21LM",
    vendor: "Aqara",
    description: "Wireless remote switch H1M (single rocker)",

    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::action(["single", "double", "hold"]),
        e::enum_("click_mode", access::ALL, ["fast", "multi"])
            .with_description("Click mode, fast: only supports single click which will be send immediately after clicking.multi: supports more events like double and hold"),
    ],

    from_zigbee: [fz::battery(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }), lumi::action_multistate(), lumi::fz_specific(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } })],
    to_zigbee: [lumi::tz_click_mode()],

    extend: [quirk_checkin_interval("1_HOUR")],

    configure: [
        // "event" mode, then multiple clicks (1: single clicks only, 2: multiple)
        zcl::write("manuSpecificLumi", 0x0009, "uint8", 1, #{ endpoint: 1, manufacturer_code: lumi::MANUFACTURER_CODE }),
        zcl::write("manuSpecificLumi", 0x0125, "uint8", 2, #{ endpoint: 1, manufacturer_code: lumi::MANUFACTURER_CODE }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
    ],
});
