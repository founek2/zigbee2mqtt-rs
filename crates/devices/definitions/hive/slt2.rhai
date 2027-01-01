// Hive SLT2 — Heating thermostat remote control
// Port of the zigbee-herdsman-converters definition (src/devices/hive.ts, "SLT2").

device(#{
    zigbee_model: ["SLT2"],
    model: "SLT2",
    vendor: "Hive",
    description: "Heating thermostat remote control",
    version: "0.0.1",

    exposes: [
        e::battery(),
    ],

    from_zigbee: [fz::battery(#{ voltage_to_percentage: "3V_2100" })],

    extend: [
        temperature(),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 9 }),
        reporting::battery_voltage(#{ endpoint: 9 }),
    ],
});
