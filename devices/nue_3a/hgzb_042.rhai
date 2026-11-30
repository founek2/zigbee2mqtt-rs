// Nue / 3A HGZB-042 — Smart light switch - 2 gang
// Port of the zigbee-herdsman-converters definition (src/devices/nue_3a.ts, "HGZB-042").

device(#{
    zigbee_model: ["FB56+ZSW1HKJ1.7", "FB56+ZSW1HKJ2.5", "FB56+ZSW1HKJ2.7"],
    model: "HGZB-042",
    vendor: "Nue / 3A",
    description: "Smart light switch - 2 gang",

    extend: [
        device_endpoints(#{ endpoints: [["top", 16], ["bottom", 17]] }),
        on_off(#{ endpoint_names: ["top", "bottom"] }),
    ],
});
