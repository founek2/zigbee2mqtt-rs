// Acuity Brands Lighting (ABL) RB56SC — Juno Retrobasics 4" and 6" LED smart downlight
// Port of the zigbee-herdsman-converters definition (src/devices/acuity_brands_lighting.ts, "RB56SC").

device(#{
    zigbee_model: ["ABL-LIGHT-Z-201"],
    model: "RB56SC",
    vendor: "Acuity Brands Lighting (ABL)",
    description: "Juno Retrobasics 4\" and 6\" LED smart downlight",

    extend: [
        light(#{ color_temp: #{ range: [200, 370], startup: false }, color: true }),
    ],
});
