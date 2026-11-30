// Airam 4713407 — LED OP A60 ZB 9W/827 E27
// Port of the zigbee-herdsman-converters definition (src/devices/airam.ts, "4713407").

device(#{
    zigbee_model: ["ZBT-DimmableLight"],
    model: "4713407",
    vendor: "Airam",
    description: "LED OP A60 ZB 9W/827 E27",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
