// Aqara WXKG12LM — Wireless mini switch (with gyroscope)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.sensor_switch.aq3").

device(#{
    zigbee_model: ["lumi.sensor_switch.aq3", "lumi.sensor_swit"],
    model: "WXKG12LM",
    vendor: "Aqara",
    description: "Wireless mini switch (with gyroscope)",

    exposes: [e::battery(), e::action(["single", "double", "hold", "release", "shake"]), e::battery_voltage()],

    from_zigbee: [
        lumi::fz_basic(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }),
        lumi::action_multistate(),
    ],

    extend: [quirk_checkin_interval("1_HOUR")],
});
