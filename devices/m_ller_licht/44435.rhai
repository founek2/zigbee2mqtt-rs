// Müller Licht 44435 — Tint LED Stripe, color, opal white
// Port of the zigbee-herdsman-converters definition (src/devices/muller_licht.ts, "44435").

device(#{
    zigbee_model: ["RGBW Lighting"],
    model: "44435",
    vendor: "Müller Licht",
    description: "Tint LED Stripe, color, opal white",

    extend: [
        muller_licht_light(#{ color_temp: #{  }, color: true }),
    ],
});
