// IKEA E1766 — TRADFRI open/close remote
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "E1766").

device(#{
    zigbee_model: ["TRADFRI open/close remote"],
    model: "E1766",
    vendor: "IKEA",
    description: "TRADFRI open/close remote",
    ota: true,

    extend: [
        ikea::configure_remote(),
        identify(#{ is_sleepy: true }),
        commands_window_covering(),
        ikea::battery(),
    ],
});
