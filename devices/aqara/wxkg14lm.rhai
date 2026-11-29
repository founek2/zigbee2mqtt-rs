// Aqara WXKG14LM — Wireless remote switch H1 (single rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.remote.b18ac1").

device(#{
    zigbee_model: ["lumi.remote.b18ac1"],
    model: "WXKG14LM",
    vendor: "Aqara",
    description: "Wireless remote switch H1 (single rocker)",

    exposes: [e::battery(), e::battery_voltage(), e::action(["single", "double", "triple", "hold"]), e::enum_("click_mode", access::ALL, ["fast", "multi"])
            .with_description("Click mode, fast: only supports single click which will be send immediately after clicking.multi: supports more events like double and hold"), e::enum_("operation_mode", access::ALL, ["command", "event"])
            .with_description("Operation mode, select \"command\" to enable bindings (wake up the device before changing modes!)")],

    from_zigbee: [lumi::action_multistate(), lumi::fz_specific(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }), fz::command_toggle()],
    to_zigbee: [lumi::tz_click_mode(), lumi::tz_operation_mode_opple()],

    extend: [quirk_checkin_interval("1_HOUR")],

    configure: [
        zcl::write("manuSpecificLumi", 0x0009, "uint8", 1, #{ endpoint: 1, manufacturer_code: lumi::MANUFACTURER_CODE, disable_response: true }),
        zcl::read("manuSpecificLumi", [0x0125], #{ endpoint: 1, manufacturer_code: lumi::MANUFACTURER_CODE }),
    ],
});
