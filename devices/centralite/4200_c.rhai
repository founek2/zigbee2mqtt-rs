// Centralite 4200-C — Smart outlet
// Port of the zigbee-herdsman-converters definition (src/devices/centralite.ts, "4200-C").

device(#{
    zigbee_model: ["4200-C"],
    model: "4200-C",
    vendor: "Centralite",
    description: "Smart outlet",

    extend: [
        on_off(#{ power_on_behavior: false }),
    ],
});
