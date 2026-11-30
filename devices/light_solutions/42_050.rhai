// Light Solutions 42-050 — LED driver CCT
// Port of the zigbee-herdsman-converters definition (src/devices/lightsolutions.ts, "42-050").

device(#{
    zigbee_model: ["42-050"],
    model: "42-050",
    vendor: "Light Solutions",
    description: "LED driver CCT",

    extend: [
        light(#{ color_temp: #{ range: [160, 450] } }),
    ],
});
