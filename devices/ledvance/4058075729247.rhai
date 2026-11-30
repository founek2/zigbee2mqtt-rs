// LEDVANCE 4058075729247 — SMART+ Filament Globe125 52 E27 Amber dimmable
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075729247").

device(#{
    zigbee_model: ["GLOBE60 FIL DIM T"],
    model: "4058075729247",
    vendor: "LEDVANCE",
    description: "SMART+ Filament Globe125 52 E27 Amber dimmable",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false }),
    ],
});
