// Paulmann 291.48 — Smart Home Zigbee LED Reflector GU10 4.8W RGBWW
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "291.48").

device(#{
    fingerprint: [
        #{ model_id: "RGBWW", manufacturer_name: "Paulmann Licht GmbH", sw_build_id: "PIIC5401" },
        #{ model_id: "RGBWW", manufacturer_name: "Paulmann Licht GmbH", sw_build_id: "PIIC5405" },
    ],
    model: "291.48",
    vendor: "Paulmann",
    description: "Smart Home Zigbee LED Reflector GU10 4.8W RGBWW",
    white_label: [
        #{ vendor: "Paulmann", model: "291.53" },
    ],

    extend: [
        light(#{ color_temp: #{ range: [153, 454] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
