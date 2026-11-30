// ShinaSystem SBM300Z6 — SiHAS IOT smart switch 6 gang
// Port of the zigbee-herdsman-converters definition (src/devices/shinasystem.ts, "SBM300Z6").

device(#{
    zigbee_model: ["SBM300Z6"],
    model: "SBM300Z6",
    vendor: "ShinaSystem",
    description: "SiHAS IOT smart switch 6 gang",

    extend: [
        device_endpoints(#{ endpoints: [["top_left", 1], ["center_left", 2], ["bottom_left", 3], ["top_right", 4], ["center_right", 5], ["bottom_right", 6]] }),
        on_off(#{ endpoint_names: ["top_left", "center_left", "bottom_left", "top_right", "center_right", "bottom_right"], power_on_behavior: false }),
    ],
});
