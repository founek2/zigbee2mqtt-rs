// Ksentry Electronics KS-SM001 — Zigbee on/off controller
// Port of the zigbee-herdsman-converters definition (src/devices/ksentry.ts, "KS-SM001").

device(#{
    zigbee_model: ["Lamp_01"],
    model: "KS-SM001",
    vendor: "Ksentry Electronics",
    description: "Zigbee on/off controller",

    extend: [
        on_off(#{ power_on_behavior: false }),
    ],
});
