// Xiaomi GZCGQ01LM — Mi light sensor
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.sen_ill.mgl01").

device(#{
    zigbee_model: ["lumi.sen_ill.mgl01"],
    model: "GZCGQ01LM",
    vendor: "Xiaomi",
    description: "Mi light sensor",
    white_label: [#{ vendor: "Xiaomi", model: "YTC4043GL" }],

    exposes: [e::battery(), e::battery_voltage()],

    from_zigbee: [
        fz::battery(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }),
        lumi::fz_specific(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }),
    ],

    extend: [quirk_checkin_interval("1_HOUR"), illuminance()],
});
