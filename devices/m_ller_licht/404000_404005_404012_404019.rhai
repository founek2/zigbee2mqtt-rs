// Müller Licht 404000/404005/404012/404019 — Tint LED bulb GU10/E14/E27 350/470/806 lumen, dimmable, color, opal white
// Port of the zigbee-herdsman-converters definition (src/devices/muller_licht.ts, "404000/404005/404012/404019").

device(#{
    zigbee_model: ["ZBT-ExtendedColor", "Bulb white+color"],
    model: "404000/404005/404012/404019",
    vendor: "Müller Licht",
    description: "Tint LED bulb GU10/E14/E27 350/470/806 lumen, dimmable, color, opal white",
    supports_enhanced_hue: #{ not: true, input_cluster: [[1, 2821]] },

    extend: [
        muller_licht_light(#{ color_temp: #{ range: [153, 556] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
