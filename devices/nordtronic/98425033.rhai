// Nordtronic 98425033 — Ceiling mounted zigbee micro smart dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/nordtronic.ts, "98425033").

device(#{
    zigbee_model: ["CoDIMZ 98425033"],
    model: "98425033",
    vendor: "Nordtronic",
    description: "Ceiling mounted zigbee micro smart dimmer",

    extend: [
        light(#{ configure_reporting: true }),
        electricity_meter(),
        sunricher::external_switch_type(),
    ],
});
