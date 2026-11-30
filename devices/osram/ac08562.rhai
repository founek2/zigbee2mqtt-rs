// OSRAM AC08562 — SMART+ Candle E14 Dimmable White
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "AC08562").

device(#{
    zigbee_model: ["B40 DIM Z3"],
    model: "AC08562",
    vendor: "OSRAM",
    description: "SMART+ Candle E14 Dimmable White",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false }),
    ],
});
