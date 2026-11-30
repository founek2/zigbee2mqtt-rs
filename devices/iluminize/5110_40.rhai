// Iluminize 5110.40 — Zigbee 3.0 LED controller, 5 Ch (12V - 24V) - 4A, RGB W/CCT LED
// Port of the zigbee-herdsman-converters definition (src/devices/iluminize.ts, "5110.40").

device(#{
    zigbee_model: ["HK-ZD-RGB-A", "5110.40", "5110.80"],
    model: "5110.40",
    vendor: "Iluminize",
    description: "Zigbee 3.0 LED controller, 5 Ch (12V - 24V) - 4A, RGB W/CCT LED",
    white_label: [
        #{ vendor: "Iluminize", model: "5110.80", description: "Zigbee 3.0 LED controller, 5 Ch (12V - 48V) - 8A, RGB W/CCT LED", fingerprint: [#{ model_id: "5110.80" }] },
    ],

    extend: [
        light(#{ color_temp: #{ range: [160, 450] }, color: true, configure_reporting: true }),
    ],
});
