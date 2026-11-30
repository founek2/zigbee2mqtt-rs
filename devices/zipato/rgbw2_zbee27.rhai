// Zipato rgbw2.zbee27 — RGBW LED bulb with dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/zipato.ts, "rgbw2.zbee27").

device(#{
    zigbee_model: ["ZHA-ColorLight"],
    model: "rgbw2.zbee27",
    vendor: "Zipato",
    description: "RGBW LED bulb with dimmer",

    extend: [
        light(#{ color_temp: #{  }, color: true }),
    ],
});
