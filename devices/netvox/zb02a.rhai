// Netvox ZB02A — Wireless wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/netvox.ts, "ZB02A").

device(#{
    zigbee_model: ["ZB02AE0ED"],
    model: "ZB02A",
    vendor: "Netvox",
    description: "Wireless wall switch",

    exposes: [
        e::action(["toggle"]),
    ],

    from_zigbee: [fz::command_toggle()],
});
