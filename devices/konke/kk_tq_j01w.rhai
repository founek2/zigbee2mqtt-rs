// Konke KK-TQ-J01W — Smart 4 key scene switch
// Port of the zigbee-herdsman-converters definition (src/devices/konke.ts, "KK-TQ-J01W").

device(#{
    zigbee_model: ["3AFE241000040002"],
    model: "KK-TQ-J01W",
    vendor: "Konke",
    description: "Smart 4 key scene switch",

    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::battery_low(),
        e::action(["hexagon", "square", "triangle", "circle"]),
    ],

    from_zigbee: [#{ cluster: "genScenes", types: ["commandRecall"],
           convert: |msg, meta| #{ action: get_from_lookup(msg.data.sceneid, #{ "241": "hexagon", "242": "square", "243": "triangle", "244": "circle" }) } }, fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } })],
});
