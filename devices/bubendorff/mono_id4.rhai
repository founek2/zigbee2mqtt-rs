// Bubendorff MONO iD4 — Rroller shutter
// Port of the zigbee-herdsman-converters definition (src/devices/bubendorff.ts, "MONO iD4").

device(#{
    zigbee_model: ["Roller Shutter with RU motor"],
    model: "MONO iD4",
    vendor: "Bubendorff",
    description: "Rroller shutter",

    extend: [
        window_covering(#{ controls: ["lift", "tilt"] }),
    ],
});
