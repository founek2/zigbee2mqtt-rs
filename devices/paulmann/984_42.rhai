// Paulmann 984.42 — Azalena Smart Home Zigbee LED Light with motion detection (HF)
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "984.42").

device(#{
    zigbee_model: ["98442", "98443"],
    model: "984.42",
    vendor: "Paulmann",
    description: "Azalena Smart Home Zigbee LED Light with motion detection (HF)",
    white_label: [
        #{ vendor: "Paulmann", model: "984.43", fingerprint: [#{ model_id: "98443" }] },
    ],

    extend: [
        light(#{ color_temp: #{ range: [153, 370] } }),
    ],
});
