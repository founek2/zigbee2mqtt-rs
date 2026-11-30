// Somfy SOMFY-1241752 — Blinds
// Port of the zigbee-herdsman-converters definition (src/devices/somfy.ts, "SOMFY-1241752").

device(#{
    zigbee_model: ["Sonesse Ultra 30 WF Li-Ion Rolle", "Sonesse2 ULTRA 30 WF Li-ion Roll"],
    model: "SOMFY-1241752",
    vendor: "Somfy",
    description: "Blinds",

    extend: [
        window_covering(#{ controls: ["lift"] }),
        battery(),
    ],
});
