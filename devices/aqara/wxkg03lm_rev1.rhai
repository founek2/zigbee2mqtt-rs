// Aqara WXKG03LM_rev1 — Wireless remote switch (single rocker), 2016 model
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.sensor_86sw1").

device(#{
    zigbee_model: ["lumi.sensor_86sw1"],
    model: "WXKG03LM_rev1",
    vendor: "Aqara",
    description: "Wireless remote switch (single rocker), 2016 model",

    exposes: [e::battery(), e::action(["single"]), e::battery_voltage()],

    from_zigbee: [
        lumi::fz_action(),
        lumi::fz_basic(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }),
    ],

    extend: [quirk_checkin_interval("1_HOUR"), lumi::prevent_reset()],
});
