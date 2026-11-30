// SLV 1001923 — VALETO LED GU10 RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/slv.ts, "1001923").

device(#{
    zigbee_model: ["ZBT-RGBWLight-AR0844"],
    model: "1001923",
    vendor: "SLV",
    description: "VALETO LED GU10 RGBW",

    extend: [
        light(#{ color_temp: #{ range: [153, 556] }, color: true }),
    ],
});
