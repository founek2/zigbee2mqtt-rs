// Paulmann 929.60 — SmartHome Zigbee LED-Modul Coin 1x6W White
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "929.60").

device(#{
    zigbee_model: ["H036-0005"],
    model: "929.60",
    vendor: "Paulmann",
    description: "SmartHome Zigbee LED-Modul Coin 1x6W White",

    extend: [
        light(),
    ],
});
