// Hive SLT6b — Heating thermostat remote control
// Port of the zigbee-herdsman-converters definition (src/devices/hive.ts, "SLT6b").

device(#{
    zigbee_model: ["SLT6b"],
    model: "SLT6b",
    vendor: "Hive",
    description: "Heating thermostat remote control",

    extend: [
        battery(),
        temperature(),
    ],
});
