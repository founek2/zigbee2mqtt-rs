// Somfy 1246037 — Blinds
// Port of the zigbee-herdsman-converters definition (src/devices/somfy.ts, "1246037").

device(#{
    zigbee_model: ["Roll Up 24 WF Li-ion Roller"],
    model: "1246037",
    vendor: "Somfy",
    description: "Blinds",

    extend: [
        window_covering(#{ controls: ["lift"] }),
        battery(),
    ],
});
