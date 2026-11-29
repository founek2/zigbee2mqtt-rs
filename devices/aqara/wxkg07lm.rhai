// Aqara WXKG07LM — Wireless remote switch D1 (double rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.remote.b286acn02").

device(#{
    zigbee_model: ["lumi.remote.b286acn02"],
    model: "WXKG07LM",
    vendor: "Aqara",
    description: "Wireless remote switch D1 (double rocker)",
    endpoints: #{ left: 1, right: 2, both: 3 },

    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::action([
            "single_left", "single_right", "single_both",
            "double_left", "double_right", "double_both",
            "hold_left", "hold_right", "hold_both",
        ]),
    ],

    from_zigbee: [
        lumi::fz_basic(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }),
        lumi::fz_action(),
        lumi::action_multistate(),
    ],

    extend: [quirk_checkin_interval("1_HOUR"), lumi::prevent_reset()],
});
