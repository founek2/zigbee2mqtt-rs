// Somfy 1241754 — Sonesse 28 WF roller shades (external battery)
// Port of the zigbee-herdsman-converters definition (src/devices/somfy.ts, "1241754").

device(#{
    zigbee_model: ["Sonesse 28 WF Zebra"],
    model: "1241754",
    vendor: "Somfy",
    description: "Sonesse 28 WF roller shades (external battery)",

    extend: [
        window_covering(#{ controls: ["lift"] }),
        battery(),
    ],
});
