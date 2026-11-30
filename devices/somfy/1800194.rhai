// Somfy 1800194 — Situo 1 channel blinds remote
// Port of the zigbee-herdsman-converters definition (src/devices/somfy.ts, "1800194").

device(#{
    zigbee_model: ["Situo 1 Zigbee"],
    model: "1800194",
    vendor: "Somfy",
    description: "Situo 1 channel blinds remote",

    extend: [
        battery(),
        commands_on_off(),
        commands_window_covering(),
    ],
});
