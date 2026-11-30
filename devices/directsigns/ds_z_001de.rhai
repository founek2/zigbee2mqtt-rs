// DIRECTSIGNS DS-Z-001DE — RGB + CCT LED Controller
// Port of the zigbee-herdsman-converters definition (src/devices/direct_signs.ts, "DS-Z-001DE").

device(#{
    zigbee_model: ["DS-Z-001DE"],
    model: "DS-Z-001DE",
    vendor: "DIRECTSIGNS",
    description: "RGB + CCT LED Controller",

    extend: [
        light(#{ color_temp: #{ range: [158, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
    ],
});
