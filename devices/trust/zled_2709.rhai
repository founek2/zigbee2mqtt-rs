// Trust ZLED-2709 — Smart Dimmable LED Bulb
// Port of the zigbee-herdsman-converters definition (src/devices/trust.ts, "ZLED-2709").

device(#{
    zigbee_model: ["ZLL-DimmableLigh"],
    model: "ZLED-2709",
    vendor: "Trust",
    description: "Smart Dimmable LED Bulb",

    extend: [
        light(),
    ],
});
