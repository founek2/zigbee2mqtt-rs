// Paulmann 924.70 — LED RGBW+ Module Recessed Light Zigbee Base Coin Single
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "924.70").

device(#{
    fingerprint: [
        #{ model_id: "RGBW", manufacturer_name: "Paulmann Licht GmbH", sw_build_id: "PIIC413" },
    ],
    model: "924.70",
    vendor: "Paulmann",
    description: "LED RGBW+ Module Recessed Light Zigbee Base Coin Single",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
