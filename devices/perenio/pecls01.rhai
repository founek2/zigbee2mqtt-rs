// Perenio PECLS01 — Flood alarm device
// Port of the zigbee-herdsman-converters definition (src/devices/perenio.ts, "PECLS01").

device(#{
    zigbee_model: ["PECLS01"],
    model: "PECLS01",
    vendor: "Perenio",
    description: "Flood alarm device",
    ota: true,

    exposes: [
        e::water_leak(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_water_leak_alarm_1(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
