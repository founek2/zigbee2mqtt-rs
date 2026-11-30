// Dawon DNS PM-S250-ZB — IOT smart switch 2 gang without neutral wire
// Port of the zigbee-herdsman-converters definition (src/devices/dawon_dns.ts, "PM-S250-ZB").

device(#{
    zigbee_model: ["PM-S250-ZB"],
    model: "PM-S250-ZB",
    vendor: "Dawon DNS",
    description: "IOT smart switch 2 gang without neutral wire",

    extend: [
        device_endpoints(#{ endpoints: [["top", 1], ["bottom", 2]] }),
        on_off(#{ endpoint_names: ["top", "bottom"], power_on_behavior: false }),
        force_power_source("Mains (single phase)"),
    ],
});
