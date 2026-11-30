// ShinaSystem SBM300Z5 — SiHAS IOT smart switch 5 gang
// Port of the zigbee-herdsman-converters definition (src/devices/shinasystem.ts, "SBM300Z5").

device(#{
    zigbee_model: ["SBM300Z5"],
    model: "SBM300Z5",
    vendor: "ShinaSystem",
    description: "SiHAS IOT smart switch 5 gang",

    extend: [
        device_endpoints(#{ endpoints: [["top_left", 1], ["center_left", 2], ["bottom_left", 3], ["top_right", 4], ["bottom_right", 5]] }),
        on_off(#{ endpoint_names: ["top_left", "center_left", "bottom_left", "top_right", "bottom_right"], power_on_behavior: false }),
    ],
});
