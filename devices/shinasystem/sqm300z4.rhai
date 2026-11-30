// ShinaSystem SQM300Z4 — SiHAS big button switch 4 gang
// Port of the zigbee-herdsman-converters definition (src/devices/shinasystem.ts, "SQM300Z4").

device(#{
    zigbee_model: ["SQM300Z4"],
    model: "SQM300Z4",
    vendor: "ShinaSystem",
    description: "SiHAS big button switch 4 gang",

    extend: [
        device_endpoints(#{ endpoints: [["top_left", 1], ["bottom_left", 2], ["top_right", 3], ["bottom_right", 4]] }),
        on_off(#{ endpoint_names: ["top_left", "bottom_left", "top_right", "bottom_right"], power_on_behavior: false }),
    ],
});
