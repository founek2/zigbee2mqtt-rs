// Aqara WXKG03LM_rev2 — Wireless remote switch (single rocker), 2018 model
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.remote.b186acn01").

device(#{
    zigbee_model: ["lumi.remote.b186acn01"],
    model: "WXKG03LM_rev2",
    vendor: "Aqara",
    description: "Wireless remote switch (single rocker), 2018 model",

    exposes: [e::battery(), e::action(["single", "double", "hold"]), e::battery_voltage()],

    from_zigbee: [
        lumi::fz_action(),
        lumi::action_multistate(),
        lumi::fz_basic(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }),
    ],

    extend: [quirk_checkin_interval("1_HOUR"), lumi::prevent_reset()],
});
