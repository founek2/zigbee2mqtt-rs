// Lubeez 12AB — zigbee 3.0 AC dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/lubeez.ts, "12AB").

device(#{
    zigbee_model: ["LUBEEZ-12AB"],
    model: "12AB",
    vendor: "Lubeez",
    description: "zigbee 3.0 AC dimmer",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
