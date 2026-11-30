// Immax 07089L — NEO SMART LED E27 5W
// Port of the zigbee-herdsman-converters definition (src/devices/immax.ts, "07089L").

device(#{
    zigbee_model: ["ZBT-CCTfilament-D0000"],
    model: "07089L",
    vendor: "Immax",
    description: "NEO SMART LED E27 5W",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] } }),
    ],
});
