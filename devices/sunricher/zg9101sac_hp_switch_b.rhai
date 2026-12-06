// Sunricher ZG9101SAC-HP-Switch-B — Zigbee AC in wall switch with metering
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "ZG9101SAC-HP-Switch-B").

device(#{
    zigbee_model: ["ON/OFF -M"],
    model: "ZG9101SAC-HP-Switch-B",
    vendor: "Sunricher",
    description: "Zigbee AC in wall switch with metering",

    extend: [
        on_off(#{ power_on_behavior: false, configure_reporting: true }),
        sunricher::external_switch_type(),
        electricity_meter(),
    ],
});
