// ROBB ROB_200-065-0 — LED Power Supply & RGBW Controller 24V 100W
// Port of the zigbee-herdsman-converters definition (src/devices/robb.ts, "ROB_200-065-0").

device(#{
    zigbee_model: ["ROB_200-065-0"],
    model: "ROB_200-065-0",
    vendor: "ROBB",
    description: "LED Power Supply & RGBW Controller 24V 100W",
    white_label: [
        #{ vendor: "Sunricher", model: "srp-zv9105-24-100cvf" },
    ],

    extend: [
        light(#{ color_temp: #{ range: [160, 450] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
    ],
});
