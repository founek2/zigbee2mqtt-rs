// Müller Licht 404028/44435 — Tint LED Panel, color, opal white
// Port of the zigbee-herdsman-converters definition (src/devices/muller_licht.ts, "404028/44435").

device(#{
    zigbee_model: ["RGB-CCT"],
    model: "404028/44435",
    vendor: "Müller Licht",
    description: "Tint LED Panel, color, opal white",

    extend: [
        muller_licht_light(#{ color_temp: #{ range: [153, 555] }, color: true }),
    ],
});
