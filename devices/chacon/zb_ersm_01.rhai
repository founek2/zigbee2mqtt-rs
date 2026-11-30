// Chacon ZB-ERSM-01 — Roller shutter module
// Port of the zigbee-herdsman-converters definition (src/devices/chacon.ts, "ZB-ERSM-01").

device(#{
    zigbee_model: ["ZB-ERSM-01"],
    model: "ZB-ERSM-01",
    vendor: "Chacon",
    description: "Roller shutter module",

    extend: [
        window_covering(#{ controls: ["lift"], cover_inverted: true, cover_mode: true }),
        commands_window_covering(#{ commands: ["open", "close", "stop"] }),
    ],
});
