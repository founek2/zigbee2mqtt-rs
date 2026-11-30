// Somfy 1241970 — Sonesse 30 DC 24V roller shades
// Port of the zigbee-herdsman-converters definition (src/devices/somfy.ts, "1241970").

device(#{
    zigbee_model: ["Sonesse 30 DC 24V Roller"],
    model: "1241970",
    vendor: "Somfy",
    description: "Sonesse 30 DC 24V roller shades",

    extend: [
        window_covering(#{ controls: ["lift"] }),
    ],
});
