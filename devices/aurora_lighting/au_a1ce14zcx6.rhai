// Aurora Lighting AU-A1CE14ZCX6 — AOne smart tuneable candle lamp bulb
// Port of the zigbee-herdsman-converters definition (src/devices/aurora_lighting.ts, "AU-A1CE14ZCX6").

device(#{
    zigbee_model: ["AU-A1CE14ZCX6"],
    model: "AU-A1CE14ZCX6",
    vendor: "Aurora Lighting",
    description: "AOne smart tuneable candle lamp bulb",

    extend: [
        light(#{ color_temp: #{ range: [200, 454] } }),
    ],
});
