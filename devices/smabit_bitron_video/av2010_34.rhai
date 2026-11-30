// SMaBiT (Bitron Video) AV2010/34 — Wall switch with 4 buttons
// Port of the zigbee-herdsman-converters definition (src/devices/bitron.ts, "AV2010/34").

device(#{
    zigbee_model: ["AV2010/34", "902010/34"],
    model: "AV2010/34",
    vendor: "SMaBiT (Bitron Video)",
    description: "Wall switch with 4 buttons",

    exposes: [
        e::action(["recall_*"]),
    ],

    from_zigbee: [fz::command_recall()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genScenes", #{ endpoint: 1 }),
    ],
});
