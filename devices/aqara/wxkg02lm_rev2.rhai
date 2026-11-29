// Aqara WXKG02LM_rev2 — Wireless remote switch (double rocker), 2018 model
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.remote.b286acn01").

device(#{
    zigbee_model: ["lumi.remote.b286acn01"],
    model: "WXKG02LM_rev2",
    vendor: "Aqara",
    description: "Wireless remote switch (double rocker), 2018 model",

    exposes: [
        e::battery(),
        e::action([
            "single_left", "single_right", "single_both",
            "double_left", "double_right", "double_both",
            "hold_left", "hold_right", "hold_both",
        ]),
        e::battery_voltage(),
    ],

    from_zigbee: [
        lumi::fz_action(),
        lumi::action_multistate(),
        lumi::fz_basic(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }),
    ],

    extend: [quirk_checkin_interval("1_HOUR"), lumi::prevent_reset()],
});
