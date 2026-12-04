// Müller Licht 45728 — Tint bulb E27 white+color
// Port of the zigbee-herdsman-converters definition (src/devices/muller_licht.ts, "45728").

device(#{
    fingerprint: [
        #{ manufacturer_name: "MLI", model_id: "Bulb white+color" },
    ],
    model: "45728",
    vendor: "Müller Licht",
    description: "Tint bulb E27 white+color",

    extend: [
        muller_licht_light(#{ color_temp: #{ range: [153, 555] }, color: true }),
    ],
});
