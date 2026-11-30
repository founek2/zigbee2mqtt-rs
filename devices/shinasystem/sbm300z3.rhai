// ShinaSystem SBM300Z3 — SiHAS IOT smart switch 3 gang
// Port of the zigbee-herdsman-converters definition (src/devices/shinasystem.ts, "SBM300Z3").

device(#{
    zigbee_model: ["SBM300Z3"],
    model: "SBM300Z3",
    vendor: "ShinaSystem",
    description: "SiHAS IOT smart switch 3 gang",

    extend: [
        device_endpoints(#{ endpoints: [["top", 1], ["center", 2], ["bottom", 3]] }),
        on_off(#{ endpoint_names: ["top", "center", "bottom"], power_on_behavior: false }),
    ],
});
