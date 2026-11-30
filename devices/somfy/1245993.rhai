// Somfy 1245993 — Sonesse 40 WireFree Zigbee Li-ion USB-C roller shade
// Port of the zigbee-herdsman-converters definition (src/devices/somfy.ts, "1245993").

device(#{
    zigbee_model: ["Sonesse2 40 WF Li-ion Roller"],
    model: "1245993",
    vendor: "Somfy",
    description: "Sonesse 40 WireFree Zigbee Li-ion USB-C roller shade",

    extend: [
        window_covering(#{ controls: ["lift"] }),
        battery(),
    ],
});
