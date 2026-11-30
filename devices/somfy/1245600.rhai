// Somfy 1245600 — Tilt only 50 WF (tilt only)
// Port of the zigbee-herdsman-converters definition (src/devices/somfy.ts, "1245600").

device(#{
    zigbee_model: ["Tilt Only 50 WF TiltOnly"],
    model: "1245600",
    vendor: "Somfy",
    description: "Tilt only 50 WF (tilt only)",

    extend: [
        window_covering(#{ controls: ["tilt"] }),
        battery(),
    ],
});
