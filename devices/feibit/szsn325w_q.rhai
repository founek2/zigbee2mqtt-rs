// Feibit SZSN325W-Q — Three-Gang Scene Switch
// Port of the zigbee-herdsman-converters definition (src/devices/feibit.ts, "SZSN325W-Q").

device(#{
    zigbee_model: ["FEB56-ZSN25YS1.3"],
    model: "SZSN325W-Q",
    vendor: "Feibit",
    description: "Three-Gang Scene Switch",

    exposes: [
        e::action(["recall_*"]),
    ],

    from_zigbee: [fz::command_recall()],
});
