// GE 45852GE — Zigbee plug-in smart dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/ge.ts, "45852GE").

device(#{
    zigbee_model: ["45852"],
    model: "45852GE",
    vendor: "GE",
    description: "Zigbee plug-in smart dimmer",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
