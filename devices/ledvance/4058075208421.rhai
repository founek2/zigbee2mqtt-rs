// LEDVANCE 4058075208421 — SMART+ candle E14 dimmable white
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075208421").

device(#{
    zigbee_model: ["LEDVANCE DIM"],
    model: "4058075208421",
    vendor: "LEDVANCE",
    description: "SMART+ candle E14 dimmable white",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false }),
    ],
});
