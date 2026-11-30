// Somfy 1241755 — Sonesse 28 WF Li-Ion roller shades
// Port of the zigbee-herdsman-converters definition (src/devices/somfy.ts, "1241755").

device(#{
    zigbee_model: ["Sonesse 28 WF Li-Ion Roller", "Sonesse 28 WF Roller", "Sonesse 28 WF Li-Ion Zebra"],
    model: "1241755",
    vendor: "Somfy",
    description: "Sonesse 28 WF Li-Ion roller shades",

    extend: [
        battery(),
        window_covering(#{ controls: ["lift"] }),
    ],
});
