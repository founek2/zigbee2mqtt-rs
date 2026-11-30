// Müller Licht 404051 — Tint LED-Spotlights, white+color 3x (1800-6500K+RGB) 19W
// Port of the zigbee-herdsman-converters definition (src/devices/muller_licht.ts, "404051").

device(#{
    zigbee_model: ["tint-Spotlights"],
    model: "404051",
    vendor: "Müller Licht",
    description: "Tint LED-Spotlights, white+color 3x (1800-6500K+RGB) 19W",

    extend: [
        muller_licht_light(#{ color_temp: #{ range: [153, 556] }, color: true }),
    ],
});
