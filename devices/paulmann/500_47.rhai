// Paulmann 500.47 — SmartHome Zigbee MaxLED RGBW controller
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "500.47").

device(#{
    fingerprint: [
        #{ model_id: "500.47" },
        #{ model_id: "RGBW", manufacturer_name: "Paulmann Licht GmbH", sw_build_id: "1400-0001" },
    ],
    model: "500.47",
    vendor: "Paulmann",
    description: "SmartHome Zigbee MaxLED RGBW controller",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true, apply_red_fix: true } }),
    ],
});
