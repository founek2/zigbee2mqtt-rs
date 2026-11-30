// Müller Licht 404024 — Tint retro LED bulb GU10, dimmable
// Port of the zigbee-herdsman-converters definition (src/devices/muller_licht.ts, "404024").

device(#{
    zigbee_model: ["ZBT-CCTLight-GU100000"],
    model: "404024",
    vendor: "Müller Licht",
    description: "Tint retro LED bulb GU10, dimmable",

    extend: [
        muller_licht_light(#{ color_temp: #{  } }),
    ],
});
