// Third Reality, Inc 3ROR0194Z — Smart Outdoor Repeater
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3ROR0194Z").

device(#{
    zigbee_model: ["3ROR0194Z"],
    model: "3ROR0194Z",
    vendor: "Third Reality, Inc",
    description: "Smart Outdoor Repeater",
    ota: true,

    extend: [
        temperature(),
        battery(),
    ],
});
