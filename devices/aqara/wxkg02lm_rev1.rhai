// Aqara WXKG02LM_rev1 — Wireless remote switch (double rocker), 2016 model
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.sensor_86sw2").

device(#{
    zigbee_model: ["lumi.sensor_86sw2", "lumi.sensor_86sw2.es1"],
    model: "WXKG02LM_rev1",
    vendor: "Aqara",
    description: "Wireless remote switch (double rocker), 2016 model",

    exposes: [
        e::battery(),
        e::action(["single_left", "single_right", "single_both"]),
        e::battery_voltage(),
        e::power_outage_count(false),
    ],

    from_zigbee: [
        lumi::fz_action(),
        lumi::fz_basic(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }),
    ],

    extend: [quirk_checkin_interval("1_HOUR"), lumi::prevent_reset()],
});
