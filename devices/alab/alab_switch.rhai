// Alab alab.switch — Four channel relay board with four inputs
// Port of the zigbee-herdsman-converters definition (src/devices/custom_devices_diy.ts, "alab.switch").

device(#{
    zigbee_model: ["alab.switch"],
    model: "alab.switch",
    vendor: "Alab",
    description: "Four channel relay board with four inputs",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3], ["l4", 4], ["in1", 5], ["in2", 6], ["in3", 7], ["in4", 8]] }),
        on_off(#{ power_on_behavior: false, configure_reporting: false, endpoint_names: ["l1", "l2", "l3", "l4"] }),
        commands_on_off(#{ endpoint_names: ["l1", "l2", "l3", "l4"] }),
        numeric(#{ name: "input_state", value_min: 0, value_max: 1, cluster: "genAnalogInput", attribute: "presentValue", description: "Input state", endpoint_names: ["in1", "in2", "in3", "in4"] }),
    ],
});
