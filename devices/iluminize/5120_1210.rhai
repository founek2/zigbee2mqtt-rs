// Iluminize 5120.1210 — Zigbee 3.0 switch mini 1x230V without neutral, 200W/400W
// Port of the zigbee-herdsman-converters definition (src/devices/iluminize.ts, "5120.1210").

device(#{
    zigbee_model: ["5120.1210"],
    model: "5120.1210",
    vendor: "Iluminize",
    description: "Zigbee 3.0 switch mini 1x230V without neutral, 200W/400W",

    extend: [
        on_off(),
    ],
});
