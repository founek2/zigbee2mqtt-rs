// Nue / 3A LXN59-2S7LX1.0 — Smart light relay - 2 gang
// Port of the zigbee-herdsman-converters definition (src/devices/nue_3a.ts, "LXN59-2S7LX1.0").

device(#{
    zigbee_model: ["LXN59-2S7LX1.0"],
    model: "LXN59-2S7LX1.0",
    vendor: "Nue / 3A",
    description: "Smart light relay - 2 gang",
    white_label: [
        #{ vendor: "Zemismart", model: "ZW-EU-02" },
    ],

    extend: [
        device_endpoints(#{ endpoints: [["left", 1], ["right", 2]] }),
        on_off(#{ endpoint_names: ["left", "right"] }),
    ],
});
