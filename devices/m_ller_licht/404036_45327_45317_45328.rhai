// Müller Licht 404036/45327/45317/45328 — Tint LED white+color
// Port of the zigbee-herdsman-converters definition (src/devices/muller_licht.ts, "404036/45327/45317/45328").

device(#{
    zigbee_model: ["tint-ExtendedColor"],
    model: "404036/45327/45317/45328",
    vendor: "Müller Licht",
    description: "Tint LED white+color",
    white_label: [
        #{ vendor: "Müller Licht", model: "404026", description: "Tint Outdoor LED-Strip white+color, 5m (IP44)" },
        #{ vendor: "Müller Licht", model: "404075", description: "Tint Lichterkette Stella white+color, 12 bulbs (IP44)" },
    ],

    extend: [
        muller_licht_light(#{ color_temp: #{ range: [153, 556] }, color: true }),
    ],
});
