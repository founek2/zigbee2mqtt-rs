// Envilar ZG102-BOX-UNIDIM — Zigbee AC phase-cut dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/envilar.ts, "ZG102-BOX-UNIDIM").

device(#{
    zigbee_model: ["ZG102-BOX-UNIDIM"],
    model: "ZG102-BOX-UNIDIM",
    vendor: "Envilar",
    description: "Zigbee AC phase-cut dimmer",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
