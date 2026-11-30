// Light Solutions 42-032 — LED driver CCT 12V - 30W - CCT
// Port of the zigbee-herdsman-converters definition (src/devices/lightsolutions.ts, "42-032").

device(#{
    zigbee_model: ["42-032"],
    model: "42-032",
    vendor: "Light Solutions",
    description: "LED driver CCT 12V - 30W - CCT",

    extend: [
        light(#{ color_temp: #{ range: [160, 450] } }),
    ],
});
