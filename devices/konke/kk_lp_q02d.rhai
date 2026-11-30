// Konke KK-LP-Q02D — Light years switch 2 gangs
// Port of the zigbee-herdsman-converters definition (src/devices/konke.ts, "KK-LP-Q02D").

device(#{
    zigbee_model: ["3AFE292000068622"],
    model: "KK-LP-Q02D",
    vendor: "Konke",
    description: "Light years switch 2 gangs",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        on_off(#{ endpoint_names: ["l1", "l2"] }),
    ],
});
