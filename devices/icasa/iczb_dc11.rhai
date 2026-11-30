// iCasa ICZB-DC11 — Zigbee 12-36V DC LED dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/icasa.ts, "ICZB-DC11").

device(#{
    zigbee_model: ["ICZB-DC11"],
    model: "ICZB-DC11",
    vendor: "iCasa",
    description: "Zigbee 12-36V DC LED dimmer",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
