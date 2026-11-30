// Honyar U86K31ND6 — 3 gang switch 
// Port of the zigbee-herdsman-converters definition (src/devices/honyar.ts, "U86K31ND6").

device(#{
    zigbee_model: ["00500c35"],
    model: "U86K31ND6",
    vendor: "Honyar",
    description: "3 gang switch ",

    extend: [
        device_endpoints(#{ endpoints: [["left", 1], ["center", 2], ["right", 3]] }),
        on_off(#{ endpoint_names: ["left", "center", "right"] }),
    ],
});
