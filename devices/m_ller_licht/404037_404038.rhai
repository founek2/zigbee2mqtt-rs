// Müller Licht 404037/404038 — CCT LED-bulb
// Port of the zigbee-herdsman-converters definition (src/devices/muller_licht.ts, "404037/404038").

device(#{
    zigbee_model: ["tint-ColorTemperature", "tint-ColorTemperature2"],
    model: "404037/404038",
    vendor: "Müller Licht",
    description: "CCT LED-bulb",

    extend: [
        muller_licht_light(#{ color_temp: #{ range: [153, 555] } }),
    ],
});
