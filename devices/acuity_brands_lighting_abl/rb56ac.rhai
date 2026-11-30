// Acuity Brands Lighting (ABL) RB56AC — Juno Retrobasics 4" and 6" LED smart adjustable downlight
// Port of the zigbee-herdsman-converters definition (src/devices/acuity_brands_lighting.ts, "RB56AC").

device(#{
    zigbee_model: ["ABL-LIGHT-Z-202"],
    model: "RB56AC",
    vendor: "Acuity Brands Lighting (ABL)",
    description: "Juno Retrobasics 4\" and 6\" LED smart adjustable downlight",

    extend: [
        light(#{ color_temp: #{ range: [200, 370], startup: false }, color: true }),
    ],
});
