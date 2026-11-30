// Gledopto GD-CZ-006 — Zigbee LED Controller WW/CW
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GD-CZ-006").

device(#{
    zigbee_model: ["HOMA2023"],
    model: "GD-CZ-006",
    vendor: "Gledopto",
    description: "Zigbee LED Controller WW/CW",

    extend: [
        gledopto_light(#{ power_on_behavior: false }),
    ],
});
