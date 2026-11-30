// Futurehome FH9127 — In-wall dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/futurehome.ts, "FH9127").

device(#{
    zigbee_model: ["FH9127"],
    model: "FH9127",
    vendor: "Futurehome",
    description: "In-wall dimmer",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
