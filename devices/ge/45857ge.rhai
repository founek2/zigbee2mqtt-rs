// GE 45857GE — Zigbee in-wall smart dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/ge.ts, "45857GE").

device(#{
    zigbee_model: ["45857"],
    model: "45857GE",
    vendor: "GE",
    description: "Zigbee in-wall smart dimmer",

    extend: [
        light(#{ configure_reporting: true }),
        electricity_meter(#{ cluster: "metering" }),
    ],
});
