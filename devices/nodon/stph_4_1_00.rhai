// NodOn STPH-4-1-00 — Temperature & humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/nodon.ts, "STPH-4-1-00").

device(#{
    zigbee_model: ["STPH-4-1-00"],
    model: "STPH-4-1-00",
    vendor: "NodOn",
    description: "Temperature & humidity sensor",
    ota: true,

    extend: [
        battery(),
        temperature(),
        humidity(),
    ],
});
