// Samotech SM309-S — Zigbee dimmer 400W with power and energy metering
// Port of the zigbee-herdsman-converters definition (src/devices/samotech.ts, "SM309-S").

device(#{
    zigbee_model: ["SM309-S"],
    model: "SM309-S",
    vendor: "Samotech",
    description: "Zigbee dimmer 400W with power and energy metering",

    extend: [
        light(#{ configure_reporting: true }),
        electricity_meter(),
        sunricher::external_switch_type(),
    ],
});
