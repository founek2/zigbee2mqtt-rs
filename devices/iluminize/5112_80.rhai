// Iluminize 5112.80 — LED controller
// Port of the zigbee-herdsman-converters definition (src/devices/iluminize.ts, "5112.80").

device(#{
    zigbee_model: ["5112.80"],
    model: "5112.80",
    vendor: "Iluminize",
    description: "LED controller",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
