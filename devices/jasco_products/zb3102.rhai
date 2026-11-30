// Jasco Products ZB3102 — Zigbee plug-in smart dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/jasco.ts, "ZB3102").

device(#{
    zigbee_model: ["35938"],
    model: "ZB3102",
    vendor: "Jasco Products",
    description: "Zigbee plug-in smart dimmer",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
