// Gewiss GWA1501 — Contact interface - 2 channels
// Port of the zigbee-herdsman-converters definition (src/devices/gewiss.ts, "GWA1501").

device(#{
    zigbee_model: ["GWA1501_BinaryInput_FC"],
    model: "GWA1501",
    vendor: "Gewiss",
    description: "Contact interface - 2 channels",
    multi_endpoint: true,

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2]] }),
        battery(),
        binary(#{ name: "input", cluster: "genBinaryInput", attribute: "presentValue", reporting: #{ min: "MIN", max: "MAX", change: 1 }, value_on: ["ON", 1], value_off: ["OFF", 0], description: "State of input I1", access: "STATE_GET", endpoint_name: "1" }),
        binary(#{ name: "input", cluster: "genBinaryInput", attribute: "presentValue", reporting: #{ min: "MIN", max: "MAX", change: 1 }, value_on: ["ON", 1], value_off: ["OFF", 0], description: "State of input I2", access: "STATE_GET", endpoint_name: "2" }),
    ],
});
