// Futurehome 4509243 — Smart puck
// Port of the zigbee-herdsman-converters definition (src/devices/futurehome.ts, "4509243").

device(#{
    zigbee_model: ["FH9130"],
    model: "4509243",
    vendor: "Futurehome",
    description: "Smart puck",
    ota: true,

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
