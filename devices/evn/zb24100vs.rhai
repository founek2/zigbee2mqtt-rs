// EVN ZB24100VS — Zigbee multicolor controller with power supply
// Port of the zigbee-herdsman-converters definition (src/devices/evn.ts, "ZB24100VS").

device(#{
    zigbee_model: ["ZB24100VS"],
    model: "ZB24100VS",
    vendor: "EVN",
    description: "Zigbee multicolor controller with power supply",

    extend: [
        light(#{ color_temp: #{ range: [160, 450] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
