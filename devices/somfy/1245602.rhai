// Somfy 1245602 — Tilt and lift blinds motor
// Port of the zigbee-herdsman-converters definition (src/devices/somfy.ts, "1245602").

device(#{
    zigbee_model: ["Tilt & Lift 25 WF Roller"],
    model: "1245602",
    vendor: "Somfy",
    description: "Tilt and lift blinds motor",

    extend: [
        window_covering(#{ controls: ["lift", "tilt"] }),
        battery(),
        identify(),
    ],
});
