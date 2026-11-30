// Iluminize 511.050 — Zigbee 3.0 LED controller for 5in1 RGB+CCT LEDs
// Port of the zigbee-herdsman-converters definition (src/devices/iluminize.ts, "511.050").

device(#{
    fingerprint: [
        #{ model_id: "511.050" },
        #{ model_id: "RGBWW Lighting", manufacturer_name: "Iluminize" },
    ],
    model: "511.050",
    vendor: "Iluminize",
    description: "Zigbee 3.0 LED controller for 5in1 RGB+CCT LEDs",

    extend: [
        light(#{ color_temp: #{ range: [155, 450] }, color: true }),
    ],
});
