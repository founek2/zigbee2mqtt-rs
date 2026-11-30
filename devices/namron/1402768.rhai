// Namron 1402768 — Zigbee LED dimmer TW 250W
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "1402768").

device(#{
    zigbee_model: ["1402768"],
    model: "1402768",
    vendor: "Namron",
    description: "Zigbee LED dimmer TW 250W",

    extend: [
        light(#{ effect: false, configure_reporting: true, color_temp: #{ range: [250, 65279] } }),
    ],
});
