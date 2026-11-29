// Aqara WXKG15LM — Wireless remote switch H1 (double rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.remote.b28ac1").

device(#{
    zigbee_model: ["lumi.remote.b28ac1"],
    model: "WXKG15LM",
    vendor: "Aqara",
    description: "Wireless remote switch H1 (double rocker)",
    white_label: [#{ vendor: "Aqara", model: "WRS-R02" }],
    ota: true,
    multi_endpoint: true,

    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::action([
            "single_left", "single_right", "single_both",
            "double_left", "double_right", "double_both",
            "triple_left", "triple_right", "triple_both",
            "hold_left", "hold_right", "hold_both",
        ]),
        e::enum_("click_mode", access::ALL, ["fast", "multi"])
            .with_description("Click mode, fast: only supports single click which will be send immediately after clicking.multi: supports more events like double and hold"),
        e::enum_("operation_mode", access::ALL, ["command", "event"])
            .with_description("Operation mode, select \"command\" to enable bindings (wake up the device before changing modes!)"),
    ],

    from_zigbee: [fz::battery(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }), lumi::action_multistate(), lumi::fz_specific(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }), fz::command_toggle()],
    to_zigbee: [lumi::tz_click_mode(), lumi::tz_operation_mode_opple()],

    extend: [lumi::zigbee_ota(), quirk_checkin_interval("1_HOUR"), identify(#{ is_sleepy: true })],

    configure: [
        // "event" mode, then multiple clicks (1: single clicks only, 2: multiple)
        zcl::write("manuSpecificLumi", 0x0009, "uint8", 1, #{ endpoint: 1, manufacturer_code: lumi::MANUFACTURER_CODE }),
        zcl::write("manuSpecificLumi", 0x0125, "uint8", 2, #{ endpoint: 1, manufacturer_code: lumi::MANUFACTURER_CODE }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
    ],
});
