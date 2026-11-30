// Somfy 1245943 — Sonesse2 28 WF Li-Ion roller shades
// Port of the zigbee-herdsman-converters definition (src/devices/somfy.ts, "1245943").

device(#{
    zigbee_model: ["Sonesse2 28 WF Li-Ion Roller"],
    model: "1245943",
    vendor: "Somfy",
    description: "Sonesse2 28 WF Li-Ion roller shades",

    extend: [
        battery(),
        window_covering(#{ controls: ["lift"] }),
    ],
});
