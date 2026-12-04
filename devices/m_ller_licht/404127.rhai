// Müller Licht 404127 — Tint LED-Strip white+color, 3 m / 6W RGB
// Port of the zigbee-herdsman-converters definition (src/devices/muller_licht.ts, "404127").

device(#{
    fingerprint: [
        #{ manufacturer_name: "MLI", model_id: "LED Strip" },
    ],
    model: "404127",
    vendor: "Müller Licht",
    description: "Tint LED-Strip white+color, 3 m / 6W RGB",

    extend: [
        muller_licht_light(#{ color_temp: #{ range: [153, 555] }, color: true }),
    ],
});
