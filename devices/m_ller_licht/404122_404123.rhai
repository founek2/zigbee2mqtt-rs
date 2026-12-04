// Müller Licht 404122/404123 — Tint smart ceiling light Cano black/silver, white+color (1800-6500K+RGB), 21w
// Port of the zigbee-herdsman-converters definition (src/devices/muller_licht.ts, "404122/404123").

device(#{
    fingerprint: [
        #{ manufacturer_name: "MLI", model_id: "Ceiling light" },
    ],
    model: "404122/404123",
    vendor: "Müller Licht",
    description: "Tint smart ceiling light Cano black/silver, white+color (1800-6500K+RGB), 21w",

    extend: [
        muller_licht_light(#{ color_temp: #{ range: [153, 555] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
    ],
});
