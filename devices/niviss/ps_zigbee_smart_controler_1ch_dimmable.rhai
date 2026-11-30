// Niviss PS-ZIGBEE-SMART-CONTROLER-1CH-DIMMABLE — Zigbee smart controller
// Port of the zigbee-herdsman-converters definition (src/devices/niviss.ts, "PS-ZIGBEE-SMART-CONTROLER-1CH-DIMMABLE").

device(#{
    zigbee_model: ["NIV-ZC-OFD"],
    model: "PS-ZIGBEE-SMART-CONTROLER-1CH-DIMMABLE",
    vendor: "Niviss",
    description: "Zigbee smart controller",

    extend: [
        light(),
    ],
});
