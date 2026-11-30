// Nue / 3A LXN56-TS27LX1.2 — Smart double GPO
// Port of the zigbee-herdsman-converters definition (src/devices/nue_3a.ts, "LXN56-TS27LX1.2").

device(#{
    zigbee_model: ["LXN56-TS27LX1.2"],
    model: "LXN56-TS27LX1.2",
    vendor: "Nue / 3A",
    description: "Smart double GPO",

    extend: [
        device_endpoints(#{ endpoints: [["left", 1], ["right", 2]] }),
        on_off(#{ endpoint_names: ["left", "right"] }),
    ],
});
