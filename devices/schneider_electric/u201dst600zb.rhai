// Schneider Electric U201DST600ZB — EZinstall3 1 gang 550W dimmer module
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "U201DST600ZB").

device(#{
    zigbee_model: ["U201DST600ZB"],
    model: "U201DST600ZB",
    vendor: "Schneider Electric",
    description: "EZinstall3 1 gang 550W dimmer module",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
