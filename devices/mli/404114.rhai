// MLI 404114 — Tint LED Bulb, E27, 806 lumen, CCT, clear
// Port of the zigbee-herdsman-converters definition (src/devices/muller_licht.ts, "404114").

device(#{
    zigbee_model: ["tint Retro Bulb white+ambiance"],
    model: "404114",
    vendor: "MLI",
    description: "Tint LED Bulb, E27, 806 lumen, CCT, clear",

    extend: [
        light(#{ color_temp: #{ range: [153, 555] } }),
    ],
});
