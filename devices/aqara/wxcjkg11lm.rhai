// Aqara WXCJKG11LM — Opple wireless switch (single band)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.remote.b286opcn01").

device(#{
    zigbee_model: ["lumi.remote.b286opcn01"],
    model: "WXCJKG11LM",
    vendor: "Aqara",
    description: "Opple wireless switch (single band)",

    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::action([
            "button_1_hold", "button_1_release", "button_1_single", "button_1_double", "button_1_triple",
            "button_2_hold", "button_2_release", "button_2_single", "button_2_double", "button_2_triple",
        ]),
        e::enum_("operation_mode", access::ALL, ["command", "event"])
            .with_description("Operation mode, select \"command\" to enable bindings (wake up the device before changing modes!)"),
    ],

    from_zigbee: [
        lumi::fz_action_on(),
        lumi::fz_action_off(),
        fz::battery(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }),
        lumi::action_multistate(),
        lumi::fz_specific(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }),
    ],
    to_zigbee: [lumi::tz_operation_mode_opple()],

    extend: [quirk_checkin_interval("1_HOUR")],

    configure: [
        zcl::write("manuSpecificLumi", 0x0009, "uint8", 1, #{ endpoint: 1, manufacturer_code: lumi::MANUFACTURER_CODE }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
    ],
});
