// Paulmann 291.46 — Smart Home Zigbee LED bulb 4.9W Matt E14 RGBWW
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "291.46").

device(#{
    fingerprint: [
        #{ model_id: "RGBWW", manufacturer_name: "Paulmann Licht GmbH", sw_build_id: "PIIC5800" },
        #{ model_id: "RGBWW", manufacturer_name: "Paulmann Licht GmbH", sw_build_id: "PIIC5809" },
        #{ model_id: "RGBWW", manufacturer_name: "Paulmann Licht GmbH", sw_build_id: "PIIC5804" },
        #{ model_id: "RGBWW", manufacturer_name: "Paulmann Licht GmbH", sw_build_id: "PIIC51104" },
    ],
    model: "291.46",
    vendor: "Paulmann",
    description: "Smart Home Zigbee LED bulb 4.9W Matt E14 RGBWW",
    white_label: [
        #{ vendor: "Paulmann", model: "291.52", fingerprint: [#{ model_id: "RGBWW", manufacturer_name: "Paulmann Licht GmbH", sw_build_id: "PIIC5800" }] },
        #{ vendor: "Paulmann", model: "291.50", fingerprint: [#{ model_id: "RGBWW", manufacturer_name: "Paulmann Licht GmbH", sw_build_id: "PIIC51104" }] },
    ],

    extend: [
        light(#{ color_temp: #{ range: [153, 454] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
