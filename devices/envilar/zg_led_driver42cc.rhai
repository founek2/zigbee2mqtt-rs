// Envilar ZG_LED_DRIVER42CC — Zigbee LED driver
// Port of the zigbee-herdsman-converters definition (src/devices/envilar.ts, "ZG_LED_DRIVER42CC").

device(#{
    zigbee_model: ["ZG_LED_DRIVER42CC"],
    model: "ZG_LED_DRIVER42CC",
    vendor: "Envilar",
    description: "Zigbee LED driver",

    extend: [
        light(),
    ],
});
