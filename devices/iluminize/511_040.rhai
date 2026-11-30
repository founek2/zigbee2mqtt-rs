// Iluminize 511.040 — Zigbee 3.0 LED-controller, 4 channel 5A, RGBW LED
// Port of the zigbee-herdsman-converters definition (src/devices/iluminize.ts, "511.040").

device(#{
    fingerprint: [
        #{ model_id: "511.040" },
        #{ model_id: "RGBW-CCT", manufacturer_name: "Iluminize" },
    ],
    model: "511.040",
    vendor: "Iluminize",
    description: "Zigbee 3.0 LED-controller, 4 channel 5A, RGBW LED",

    extend: [
        light(#{ color_temp: #{  }, color: true }),
    ],
});
