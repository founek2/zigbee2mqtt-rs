// Paulmann 929.66 — Smart home Zigbee LED module coin 1x2.5W RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "929.66").

device(#{
    zigbee_model: ["H036-0007"],
    model: "929.66",
    vendor: "Paulmann",
    description: "Smart home Zigbee LED module coin 1x2.5W RGBW",

    extend: [
        light(#{ color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
