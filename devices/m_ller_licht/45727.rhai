// Müller Licht 45727 — Tint Amela 42cm, white+ambiance (1800-6500K)
// Port of the zigbee-herdsman-converters definition (src/devices/muller_licht.ts, "45727").

device(#{
    fingerprint: [
        #{ manufacturer_name: "MLI", model_id: "Bulb white" },
    ],
    model: "45727",
    vendor: "Müller Licht",
    description: "Tint Amela 42cm, white+ambiance (1800-6500K)",

    extend: [
        muller_licht_light(#{ color_temp: #{ range: [153, 555] } }),
    ],
});
