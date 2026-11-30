// ShinaSystem SBM300Z2 — SiHAS IOT smart switch 2 gang
// Port of the zigbee-herdsman-converters definition (src/devices/shinasystem.ts, "SBM300Z2").

device(#{
    zigbee_model: ["SBM300Z2"],
    model: "SBM300Z2",
    vendor: "ShinaSystem",
    description: "SiHAS IOT smart switch 2 gang",

    extend: [
        device_endpoints(#{ endpoints: [["top", 1], ["bottom", 2]] }),
        on_off(#{ endpoint_names: ["top", "bottom"], power_on_behavior: false }),
    ],
});
