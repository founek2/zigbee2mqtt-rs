// Sercomm SE-RZ11 — Boiler control relay module used in Enel Homix system
// Port of the zigbee-herdsman-converters definition (src/devices/sercomm.ts, "SE-RZ11").

device(#{
    zigbee_model: ["SE-RZ11"],
    model: "SE-RZ11",
    vendor: "Sercomm",
    description: "Boiler control relay module used in Enel Homix system",

    extend: [
        on_off(#{ power_on_behavior: false }),
    ],
});
