// Hive SLT3 — Heating thermostat remote control
// Port of the zigbee-herdsman-converters definition (src/devices/hive.ts, "SLT3").

device(#{
    zigbee_model: ["SLT3"],
    model: "SLT3",
    vendor: "Hive",
    description: "Heating thermostat remote control",

    exposes: [
        e::battery(),
    ],

    from_zigbee: [fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 9 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 9 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 9 }),
    ],
});
