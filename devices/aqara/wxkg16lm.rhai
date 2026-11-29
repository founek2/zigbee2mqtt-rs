// Aqara WXKG16LM — Wireless remote switch E1 (single rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.remote.acn003").

device(#{
    zigbee_model: ["lumi.remote.acn003"],
    model: "WXKG16LM",
    vendor: "Aqara",
    description: "Wireless remote switch E1 (single rocker)",

    exposes: [e::battery(), e::battery_voltage(), e::action(["single", "double", "hold"]), e::enum_("click_mode", access::ALL, ["fast", "multi"])
            .with_description("Click mode, fast: only supports single click which will be send immediately after clicking.multi: supports more events like double and hold")],

    from_zigbee: [lumi::action_multistate(), lumi::fz_specific(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } })],
    to_zigbee: [lumi::tz_click_mode()],

    extend: [quirk_checkin_interval("1_HOUR")],

    configure: [zcl::write("manuSpecificLumi", 0x0125, "uint8", 2, #{ endpoint: 1, manufacturer_code: lumi::MANUFACTURER_CODE })],
});
