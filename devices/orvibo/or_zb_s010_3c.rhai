// ORVIBO OR-ZB-S010-3C — Smart socket
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "OR-ZB-S010-3C").

device(#{
    zigbee_model: ["ORVIBO Socket", "93e29b89b2ee45bea5bdbb7679d75d24"],
    model: "OR-ZB-S010-3C",
    vendor: "ORVIBO",
    description: "Smart socket",

    extend: [
        on_off(),
    ],
});
