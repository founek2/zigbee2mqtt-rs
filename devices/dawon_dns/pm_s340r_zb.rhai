// Dawon DNS PM-S340R-ZB — IOT smart switch 3 gang without neutral wire
// Port of the zigbee-herdsman-converters definition (src/devices/dawon_dns.ts, "PM-S340R-ZB").

device(#{
    zigbee_model: ["PM-S340R-ZB"],
    model: "PM-S340R-ZB",
    vendor: "Dawon DNS",
    description: "IOT smart switch 3 gang without neutral wire",

    extend: [
        device_endpoints(#{ endpoints: [["top", 1], ["center", 2], ["bottom", 3]] }),
        on_off(#{ endpoint_names: ["top", "center", "bottom"], power_on_behavior: false }),
    ],
});
