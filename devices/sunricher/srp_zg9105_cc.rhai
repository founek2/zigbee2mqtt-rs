// Sunricher SRP-ZG9105-CC — Constant Current Zigbee LED dimmable driver
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SRP-ZG9105-CC").

device(#{
    zigbee_model: ["HK-ZD-DIM-A"],
    model: "SRP-ZG9105-CC",
    vendor: "Sunricher",
    description: "Constant Current Zigbee LED dimmable driver",

    extend: [
        light(#{ configure_reporting: true }),
        sunricher::external_switch_type(),
    ],
});
