// Müller Licht 45730 — Tint candle E14 white+color
// Port of the zigbee-herdsman-converters definition (src/devices/muller_licht.ts, "45730").

device(#{
    fingerprint: [
        #{ manufacturer_name: "MLI", model_id: "Candle white+color" },
    ],
    model: "45730",
    vendor: "Müller Licht",
    description: "Tint candle E14 white+color",

    extend: [
        muller_licht_light(#{ color_temp: #{ range: [153, 555] }, color: true }),
    ],
});
