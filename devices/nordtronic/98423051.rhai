// Nordtronic 98423051 — Zigbee switch 400W
// Port of the zigbee-herdsman-converters definition (src/devices/nordtronic.ts, "98423051").

device(#{
    zigbee_model: ["BoxRelay2 98423051", "98423051", "BoxRelayZ 98423051"],
    model: "98423051",
    vendor: "Nordtronic",
    description: "Zigbee switch 400W",

    extend: [
        on_off(),
    ],
});
