// Namron 4512764 — Zigbee water leak sensor
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512764").

device(#{
    zigbee_model: ["4512764"],
    model: "4512764",
    vendor: "Namron",
    description: "Zigbee water leak sensor",

    exposes: [
        e::battery_low(),
        e::water_leak(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_water_leak_alarm_1(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
