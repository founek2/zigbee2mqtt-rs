// Somfy 1003296 — Sonesse2 28 WF roller shades
// Port of the zigbee-herdsman-converters definition (src/devices/somfy.ts, "1003296").

device(#{
    zigbee_model: ["Sonesse2 28 WF Roller"],
    model: "1003296",
    vendor: "Somfy",
    description: "Sonesse2 28 WF roller shades",

    extend: [
        battery(),
        window_covering(#{ controls: ["lift"] }),
    ],
});
