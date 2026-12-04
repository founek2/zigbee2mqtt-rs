// The Light Group S57007 — SLC SmartOne Zigbee remote control Zigbee IP20
// Port of the zigbee-herdsman-converters definition (src/devices/the_light_group.ts, "S57007").

device(#{
    zigbee_model: ["S57007"],
    model: "S57007",
    vendor: "The Light Group",
    description: "SLC SmartOne Zigbee remote control Zigbee IP20",

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3]] }),
        battery(),
        commands_on_off(#{ endpoint_names: ["1", "2", "3"] }),
        commands_scenes(#{ endpoint_names: ["1", "2", "3"] }),
    ],
});
