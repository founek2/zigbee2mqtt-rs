// SLV 1005318 — VALETO LED E27 RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/slv.ts, "1005318").

device(#{
    zigbee_model: ["1005318"],
    model: "1005318",
    vendor: "SLV",
    description: "VALETO LED E27 RGBW",

    extend: [
        light(#{ color_temp: #{ range: [153, 555] }, color: true }),
    ],
});
