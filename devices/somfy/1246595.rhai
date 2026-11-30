// Somfy 1246595 — Glydea2 Ultra 50 WF Zigbee curtain motor
// Port of the zigbee-herdsman-converters definition (src/devices/somfy.ts, "1246595").

device(#{
    zigbee_model: ["Glydea 2 Ultra WF Curtain"],
    model: "1246595",
    vendor: "Somfy",
    description: "Glydea2 Ultra 50 WF Zigbee curtain motor",

    extend: [
        window_covering(#{ controls: ["lift"] }),
        battery(),
    ],
});
