// Swann SWO-KEF1PA — Key fob remote
// Port of the zigbee-herdsman-converters definition (src/devices/swann.ts, "SWO-KEF1PA").

device(#{
    zigbee_model: ["SWO-KEF1PA"],
    model: "SWO-KEF1PA",
    vendor: "Swann",
    description: "Key fob remote",

    exposes: [
        e::action(["home", "sleep", "away", "panic"]),
    ],

    from_zigbee: [fz::command_arm(), fz::command_panic()],
});
