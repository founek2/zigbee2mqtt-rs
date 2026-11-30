// ShinaSystem SQM300Z6 — SiHAS big button switch 6 gang
// Port of the zigbee-herdsman-converters definition (src/devices/shinasystem.ts, "SQM300Z6").

device(#{
    zigbee_model: ["SQM300Z6"],
    model: "SQM300Z6",
    vendor: "ShinaSystem",
    description: "SiHAS big button switch 6 gang",

    extend: [
        device_endpoints(#{ endpoints: [["top_left", 1], ["center_left", 2], ["bottom_left", 3], ["top_right", 4], ["center_right", 5], ["bottom_right", 6]] }),
        on_off(#{ endpoint_names: ["top_left", "center_left", "bottom_left", "top_right", "center_right", "bottom_right"], power_on_behavior: false }),
    ],
});
