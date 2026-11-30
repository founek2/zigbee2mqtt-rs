// Gewiss GWA1522 — Switch actuator 2 channels with input
// Port of the zigbee-herdsman-converters definition (src/devices/gewiss.ts, "GWA1522").

device(#{
    zigbee_model: ["GWA1522_Actuator_2_CH"],
    model: "GWA1522",
    vendor: "Gewiss",
    description: "Switch actuator 2 channels with input",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        on_off(#{ endpoint_names: ["l1", "l2"] }),
    ],
});
