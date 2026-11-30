// Shada 0190015 — LED dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/shada.ts, "0190015").

device(#{
    zigbee_model: ["0190015"],
    model: "0190015",
    vendor: "Shada",
    description: "LED dimmer",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
