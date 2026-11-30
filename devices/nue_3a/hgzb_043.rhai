// Nue / 3A HGZB-043 — Smart light switch - 3 gang
// Port of the zigbee-herdsman-converters definition (src/devices/nue_3a.ts, "HGZB-043").

device(#{
    zigbee_model: ["FB56+ZSW1IKJ1.7", "FB56+ZSW1IKJ2.5", "FB56+ZSW1IKJ2.7"],
    model: "HGZB-043",
    vendor: "Nue / 3A",
    description: "Smart light switch - 3 gang",

    extend: [
        device_endpoints(#{ endpoints: [["top", 16], ["center", 17], ["bottom", 18]] }),
        on_off(#{ endpoint_names: ["top", "center", "bottom"] }),
    ],
});
