// Dawon DNS PM-S140R-ZB — IOT smart switch 1 gang router without neutral wire
// Port of the zigbee-herdsman-converters definition (src/devices/dawon_dns.ts, "PM-S140R-ZB").

device(#{
    zigbee_model: ["PM-S140R-ZB"],
    model: "PM-S140R-ZB",
    vendor: "Dawon DNS",
    description: "IOT smart switch 1 gang router without neutral wire",

    extend: [
        on_off(#{ power_on_behavior: false }),
    ],
});
