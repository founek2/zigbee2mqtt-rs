// Envilar 5463 — Zigbee CCT dimmable LED driver
// Port of the zigbee-herdsman-converters definition (src/devices/envilar.ts, "5463").

device(#{
    zigbee_model: ["5463"],
    model: "5463",
    vendor: "Envilar",
    description: "Zigbee CCT dimmable LED driver",

    extend: [
        light(#{ color_temp: #{ range: [160, 450] } }),
        identify(),
    ],
});
