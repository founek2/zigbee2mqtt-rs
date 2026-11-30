// Third Reality 3RSS007Z — Smart light switch
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RSS007Z").

device(#{
    zigbee_model: ["3RSS007Z"],
    model: "3RSS007Z",
    vendor: "Third Reality",
    description: "Smart light switch",
    disable_default_response: true,

    extend: [
        on_off(),
    ],
});
