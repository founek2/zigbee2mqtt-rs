// Sunricher SR-ZG2836D5 — Zigbee smart remote
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG2836D5").

device(#{
    zigbee_model: ["HK-ZRC-K5&RS-TL"],
    model: "SR-ZG2836D5",
    vendor: "Sunricher",
    description: "Zigbee smart remote",

    extend: [
        battery(),
        commands_on_off(),
        commands_level_ctrl(),
        commands_window_covering(),
        commands_color_ctrl(),
        commands_scenes(),
    ],
});
