// LEDVANCE 4058075729148 — SMART+ Spot PAR16 50 GU10 dimmable white
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075729148").

device(#{
    zigbee_model: ["PAR16 DIM T"],
    model: "4058075729148",
    vendor: "LEDVANCE",
    description: "SMART+ Spot PAR16 50 GU10 dimmable white",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false }),
    ],
});
