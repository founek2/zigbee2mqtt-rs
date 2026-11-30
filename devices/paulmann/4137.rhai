// Paulmann 4137 — Smart Home Zigbee LED bulb 9,3W Matt E27 RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "4137").

device(#{
    zigbee_model: ["RGBCW_LIGHT"],
    model: "4137",
    vendor: "Paulmann",
    description: "Smart Home Zigbee LED bulb 9,3W Matt E27 RGBW",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
