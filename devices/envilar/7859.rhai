// Envilar 7859 — ZigBee DIN Rail Smart Dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/envilar.ts, "7859").

device(#{
    zigbee_model: ["7859"],
    model: "7859",
    vendor: "Envilar",
    description: "ZigBee DIN Rail Smart Dimmer",

    extend: [
        light(#{ configure_reporting: true }),
        electricity_meter(),
    ],
});
