// Immax 07046L — 4-Touch single click buttons
// Port of the zigbee-herdsman-converters definition (src/devices/immax.ts, "07046L").

device(#{
    zigbee_model: ["Keyfob-ZB3.0"],
    model: "07046L",
    vendor: "Immax",
    description: "4-Touch single click buttons",

    exposes: [
        e::action(["disarm", "arm_stay", "arm_away", "panic"]),
    ],

    from_zigbee: [fz::command_arm(), fz::command_panic()],
});
