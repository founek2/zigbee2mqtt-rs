// Aqara WXKG05LM — Wireless remote switch T1 (single rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.remote.b186acn03").

device(#{
    zigbee_model: ["lumi.remote.b186acn03"],
    model: "WXKG05LM",
    vendor: "Aqara",
    description: "Wireless remote switch T1 (single rocker)",

    exposes: [e::action(["single", "double", "hold"]), e::battery()],

    from_zigbee: [lumi::fz_action(), lumi::action_multistate(), fz::battery(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }), lumi::fz_specific(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } })],

    extend: [quirk_checkin_interval("1_HOUR")],
});
