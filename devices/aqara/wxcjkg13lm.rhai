// Aqara WXCJKG13LM — Opple wireless switch (triple band)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.remote.b686opcn01").

device(#{
    zigbee_model: ["lumi.remote.b686opcn01"],
    model: "WXCJKG13LM",
    vendor: "Aqara",
    description: "Opple wireless switch (triple band)",

    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::action(["button_1_hold", "button_1_release", "button_1_single", "button_1_double", "button_1_triple", "button_2_hold", "button_2_release", "button_2_single", "button_2_double", "button_2_triple", "button_3_hold", "button_3_release", "button_3_single", "button_3_double", "button_3_triple", "button_4_hold", "button_4_release", "button_4_single", "button_4_double", "button_4_triple", "button_5_hold", "button_5_release", "button_5_single", "button_5_double", "button_5_triple", "button_6_hold", "button_6_release", "button_6_single", "button_6_double", "button_6_triple"]),
        e::enum_("operation_mode", access::ALL, ["command", "event"])
            .with_description("Operation mode, select \"command\" to enable bindings (wake up the device before changing modes!)"),
        e::power_outage_count(false),
    ],

    from_zigbee: [
        lumi::fz_action_on(),
        lumi::fz_action_off(),
        lumi::fz_action_step(),
        lumi::fz_action_move(),
        lumi::fz_action_stop(),
        lumi::fz_action_step_color_temp(),
        lumi::fz_action_move_color_temp(),
        fz::battery(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }),
        lumi::action_multistate(),
        lumi::fz_specific(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }),
    ],
    to_zigbee: [lumi::tz_operation_mode_opple()],

    extend: [quirk_checkin_interval("1_HOUR")],

    configure: [
        zcl::write("manuSpecificLumi", 0x0009, "uint8", 1, #{ endpoint: 1, manufacturer_code: lumi::MANUFACTURER_CODE }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("lightingColorCtrl", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
    ],
});
