// Dawon DNS PM-S150-ZB — IOT smart switch 1 gang router without neutral wire
// Port of the zigbee-herdsman-converters definition (src/devices/dawon_dns.ts, "PM-S150-ZB").

device(#{
    zigbee_model: ["PM-S150-ZB"],
    model: "PM-S150-ZB",
    vendor: "Dawon DNS",
    description: "IOT smart switch 1 gang router without neutral wire",

    extend: [
        on_off(#{ power_on_behavior: false }),
        force_power_source("Mains (single phase)"),
    ],
});
