// Gewiss GWA1502 — Contact interface - 2 channels - 230V
// Port of the zigbee-herdsman-converters definition (src/devices/gewiss.ts, "GWA1502").

device(#{
    zigbee_model: ["GWA1502_BinaryInput230V"],
    model: "GWA1502",
    vendor: "Gewiss",
    description: "Contact interface - 2 channels - 230V",
    multi_endpoint: true,

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2]] }),
        binary(#{ name: "input", cluster: "genBinaryInput", attribute: "presentValue", reporting: #{ min: "MIN", max: "1_HOUR", change: 1 }, value_on: ["ON", 1], value_off: ["OFF", 0], description: "State of input I1", access: "STATE_GET", endpoint_name: "1" }),
        binary(#{ name: "input", cluster: "genBinaryInput", attribute: "presentValue", reporting: #{ min: "MIN", max: "1_HOUR", change: 1 }, value_on: ["ON", 1], value_off: ["OFF", 0], description: "State of input I2", access: "STATE_GET", endpoint_name: "2" }),
    ],
});
