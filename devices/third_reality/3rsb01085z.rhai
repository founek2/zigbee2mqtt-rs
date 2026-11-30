// Third Reality 3RSB01085Z — Smart Scene Button S3
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RSB01085Z").

device(#{
    zigbee_model: ["3RSB01085Z"],
    model: "3RSB01085Z",
    vendor: "Third Reality",
    description: "Smart Scene Button S3",
    ota: true,

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3]] }),
        action_enum_lookup(#{ endpoint_names: ["1", "2", "3"], cluster: "genMultistateInput", attribute: "presentValue", action_lookup: [["release", 255], ["single", 1], ["double", 2], ["hold", 0]] }),
        identify(),
        battery(),
    ],
});
