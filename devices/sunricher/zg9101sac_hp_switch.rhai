// Sunricher ZG9101SAC-HP-Switch — Zigbee AC in wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "ZG9101SAC-HP-Switch").

device(#{
    zigbee_model: ["ON/OFF", "ZIGBEE-SWITCH"],
    model: "ZG9101SAC-HP-Switch",
    vendor: "Sunricher",
    description: "Zigbee AC in wall switch",

    extend: [
        on_off(#{ power_on_behavior: false, configure_reporting: true }),
        sunricher::external_switch_type(),
    ],
});
