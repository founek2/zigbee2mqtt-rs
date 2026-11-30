// Konke KK-LP-Q03D — Light years switch 3 gangs
// Port of the zigbee-herdsman-converters definition (src/devices/konke.ts, "KK-LP-Q03D").

device(#{
    zigbee_model: ["3AFE292000068623"],
    model: "KK-LP-Q03D",
    vendor: "Konke",
    description: "Light years switch 3 gangs",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3]] }),
        on_off(#{ endpoint_names: ["l1", "l2", "l3"] }),
    ],
});
