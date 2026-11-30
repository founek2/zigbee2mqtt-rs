// Linkind ZL100010008 — Zigbee LED 9W 2700K A19 bulb, dimmable
// Port of the zigbee-herdsman-converters definition (src/devices/linkind.ts, "ZL100010008").

device(#{
    zigbee_model: ["ZBT-DIMLight-GLS0010"],
    model: "ZL100010008",
    vendor: "Linkind",
    description: "Zigbee LED 9W 2700K A19 bulb, dimmable",

    extend: [
        light(),
    ],
});
