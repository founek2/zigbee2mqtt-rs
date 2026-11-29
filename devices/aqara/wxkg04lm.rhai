// Aqara WXKG04LM — Wireless remote switch T1 (double rocker)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.remote.b286acn03").

device(#{
    zigbee_model: ["lumi.remote.b286acn03"],
    model: "WXKG04LM",
    vendor: "Aqara",
    description: "Wireless remote switch T1 (double rocker)",
    endpoints: #{ left: 1, right: 2, both: 3 },
    ota: true,

    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::action([
            "button_1_hold", "button_1_release", "button_1_single", "button_1_double", "button_1_triple",
            "button_2_hold", "button_2_release", "button_2_single", "button_2_double", "button_2_triple",
            "button_3_hold", "button_3_release", "button_3_single", "button_3_double", "button_3_triple",
        ]),
    ],

    from_zigbee: [lumi::fz_basic(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }), lumi::action_multistate(), lumi::fz_specific(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } })],

    extend: [quirk_checkin_interval("1_HOUR"), lumi::zigbee_ota()],
});
