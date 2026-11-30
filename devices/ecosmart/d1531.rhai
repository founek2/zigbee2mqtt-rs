// EcoSmart D1531 — A19 bright white bulb
// Port of the zigbee-herdsman-converters definition (src/devices/ecosmart.ts, "D1531").

device(#{
    zigbee_model: ["\u0000\u0002\u0000\u0004\u0000\u000c^I\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u000e", "\u0000\u0002\u0000\u0004^��&\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u000e"],
    model: "D1531",
    vendor: "EcoSmart",
    description: "A19 bright white bulb",

    extend: [
        light(),
    ],
});
