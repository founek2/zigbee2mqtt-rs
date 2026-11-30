// ShinaSystem SBM300Z4 — SiHAS IOT smart switch 4 gang
// Port of the zigbee-herdsman-converters definition (src/devices/shinasystem.ts, "SBM300Z4").

device(#{
    zigbee_model: ["SBM300Z4"],
    model: "SBM300Z4",
    vendor: "ShinaSystem",
    description: "SiHAS IOT smart switch 4 gang",

    extend: [
        device_endpoints(#{ endpoints: [["top_left", 1], ["bottom_left", 2], ["top_right", 3], ["bottom_right", 4]] }),
        on_off(#{ endpoint_names: ["top_left", "bottom_left", "top_right", "bottom_right"], power_on_behavior: false }),
    ],
});
