// Heimgard Technologies HT-SMO-2 — Smoke detector
// Port of the zigbee-herdsman-converters definition (src/devices/heimgard_technologies.ts, "HT-SMO-2").

device(#{
    zigbee_model: ["HT-SMO-2"],
    model: "HT-SMO-2",
    vendor: "Heimgard Technologies",
    description: "Smoke detector",
    ota: true,

    exposes: [
        e::smoke(),
        e::battery_low(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_smoke_alarm_1(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
