// Müller Licht 45723 — Tint spotlight GU10 white+color
// Port of the zigbee-herdsman-converters definition (src/devices/muller_licht.ts, "45723").

device(#{
    fingerprint: [
        #{ manufacturer_name: "MLI", model_id: "GU10 white+color" },
    ],
    model: "45723",
    vendor: "Müller Licht",
    description: "Tint spotlight GU10 white+color",

    extend: [
        muller_licht_light(#{ color_temp: #{ range: [153, 555] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
    ],
});
