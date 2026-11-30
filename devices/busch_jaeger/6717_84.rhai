// Busch-Jaeger 6717-84 — Adaptor plug
// Port of the zigbee-herdsman-converters definition (src/devices/busch_jaeger.ts, "6717-84").

device(#{
    zigbee_model: ["PU01"],
    model: "6717-84",
    vendor: "Busch-Jaeger",
    description: "Adaptor plug",

    extend: [
        on_off(),
    ],
});
