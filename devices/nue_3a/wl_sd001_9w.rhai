// Nue / 3A WL-SD001-9W — 9W RGB LED downlight
// Port of the zigbee-herdsman-converters definition (src/devices/nue_3a.ts, "WL-SD001-9W").

device(#{
    zigbee_model: ["LXN60-LS27-Z30", "FEB56-ZCW2CLX1.0"],
    model: "WL-SD001-9W",
    vendor: "Nue / 3A",
    description: "9W RGB LED downlight",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: true }),
    ],
});
