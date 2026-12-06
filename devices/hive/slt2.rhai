// Hive SLT2 — Heating thermostat remote control
// Port of the zigbee-herdsman-converters definition (src/devices/hive.ts, "SLT2").

device(#{
    zigbee_model: ["SLT2"],
    model: "SLT2",
    vendor: "Hive",
    description: "Heating thermostat remote control",

    exposes: [
        e::battery(),
    ],

    from_zigbee: [fz::battery(#{ voltage_to_percentage: "3V_2100" })],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 9 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 9 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 9 }),
    ],
});
