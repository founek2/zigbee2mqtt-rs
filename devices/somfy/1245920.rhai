// Somfy 1245920 — Sonesse2 40 Zigbee roller shades
// Port of the zigbee-herdsman-converters definition (src/devices/somfy.ts, "1245920").

device(#{
    zigbee_model: ["Sonesse2 40 Zigbee Roller"],
    model: "1245920",
    vendor: "Somfy",
    description: "Sonesse2 40 Zigbee roller shades",

    extend: [
        window_covering(#{ controls: ["lift"] }),
    ],
});
