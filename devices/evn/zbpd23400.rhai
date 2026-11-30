// EVN ZBPD23400 — Zigbee AC dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/evn.ts, "ZBPD23400").

device(#{
    zigbee_model: ["ZBPD23400"],
    model: "ZBPD23400",
    vendor: "EVN",
    description: "Zigbee AC dimmer",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
