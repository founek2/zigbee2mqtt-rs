// Dawon DNS PM-S240R-ZB — IOT smart switch 2 gang without neutral wire
// Port of the zigbee-herdsman-converters definition (src/devices/dawon_dns.ts, "PM-S240R-ZB").

device(#{
    zigbee_model: ["PM-S240R-ZB"],
    model: "PM-S240R-ZB",
    vendor: "Dawon DNS",
    description: "IOT smart switch 2 gang without neutral wire",

    extend: [
        device_endpoints(#{ endpoints: [["top", 1], ["bottom", 2]] }),
        on_off(#{ endpoint_names: ["top", "bottom"], power_on_behavior: false }),
    ],
});
