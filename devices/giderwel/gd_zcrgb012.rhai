// GIDERWEL GD-ZCRGB012 — Smart Zigbee RGB LED strip controller
// Port of the zigbee-herdsman-converters definition (src/devices/giderwel.ts, "GD-ZCRGB012").

device(#{
    zigbee_model: ["A10"],
    model: "GD-ZCRGB012",
    vendor: "GIDERWEL",
    description: "Smart Zigbee RGB LED strip controller",

    extend: [
        light(#{ color: #{ modes: ["xy", "hs"] } }),
    ],
});
