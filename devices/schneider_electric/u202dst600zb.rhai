// Schneider Electric U202DST600ZB — EZinstall3 2 gang 2x300W dimmer module
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "U202DST600ZB").

device(#{
    zigbee_model: ["U202DST600ZB"],
    model: "U202DST600ZB",
    vendor: "Schneider Electric",
    description: "EZinstall3 2 gang 2x300W dimmer module",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 10], ["l2", 11]] }),
        light(#{ endpoint_names: ["l1", "l2"], configure_reporting: true }),
    ],
});
