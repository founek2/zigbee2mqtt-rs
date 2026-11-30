// Dawon DNS PM-S140-ZB — IOT smart switch 1 gang without neutral wire
// Port of the zigbee-herdsman-converters definition (src/devices/dawon_dns.ts, "PM-S140-ZB").

device(#{
    zigbee_model: ["PM-S140-ZB"],
    model: "PM-S140-ZB",
    vendor: "Dawon DNS",
    description: "IOT smart switch 1 gang without neutral wire",

    extend: [
        on_off(#{ power_on_behavior: false }),
    ],
});
