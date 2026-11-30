// LEDVANCE 4058075729223 — SMART+ Filament Edison 52 E27 Amber dimmable
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075729223").

device(#{
    zigbee_model: ["EDISON60 FIL DIM T"],
    model: "4058075729223",
    vendor: "LEDVANCE",
    description: "SMART+ Filament Edison 52 E27 Amber dimmable",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false }),
    ],
});
