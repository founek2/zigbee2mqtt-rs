// Müller Licht 404065 — tint LED-Globe Retro Gold XXL E27
// Port of the zigbee-herdsman-converters definition (src/devices/muller_licht.ts, "404065").

device(#{
    zigbee_model: ["Retro Bulb Gold XXL white+ambiance"],
    model: "404065",
    vendor: "Müller Licht",
    description: "tint LED-Globe Retro Gold XXL E27",

    extend: [
        muller_licht_light(#{ color_temp: #{ range: [153, 555] } }),
    ],
});
