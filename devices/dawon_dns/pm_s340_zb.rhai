// Dawon DNS PM-S340-ZB — IOT smart switch 3 gang without neutral wire
// Port of the zigbee-herdsman-converters definition (src/devices/dawon_dns.ts, "PM-S340-ZB").

device(#{
    zigbee_model: ["PM-S340-ZB"],
    model: "PM-S340-ZB",
    vendor: "Dawon DNS",
    description: "IOT smart switch 3 gang without neutral wire",

    extend: [
        device_endpoints(#{ endpoints: [["top", 1], ["center", 2], ["bottom", 3]] }),
        on_off(#{ endpoint_names: ["top", "center", "bottom"], power_on_behavior: false }),
    ],
});
