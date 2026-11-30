// Müller Licht 404006/404008/404004 — Tint LED bulb GU10/E14/E27 350/470/806 lumen, dimmable, opal white
// Port of the zigbee-herdsman-converters definition (src/devices/muller_licht.ts, "404006/404008/404004").

device(#{
    zigbee_model: ["ZBT-ColorTemperature"],
    model: "404006/404008/404004",
    vendor: "Müller Licht",
    description: "Tint LED bulb GU10/E14/E27 350/470/806 lumen, dimmable, opal white",

    extend: [
        muller_licht_light(#{ color_temp: #{ range: [153, 370] } }),
    ],
});
