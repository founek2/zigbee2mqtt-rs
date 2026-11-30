// Iluminize 5120.1200 — Zigbee 3.0 switch mini 1x230V with neutral, 200W/400W
// Port of the zigbee-herdsman-converters definition (src/devices/iluminize.ts, "5120.1200").

device(#{
    zigbee_model: ["5120.1200"],
    model: "5120.1200",
    vendor: "Iluminize",
    description: "Zigbee 3.0 switch mini 1x230V with neutral, 200W/400W",

    extend: [
        on_off(),
    ],
});
