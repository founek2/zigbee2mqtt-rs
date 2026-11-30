// LEDVANCE 4058075729209 — SMART+ Filament Classic A 52 E27 Amber dimmable
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075729209").

device(#{
    zigbee_model: ["A60 FIL DIM T"],
    model: "4058075729209",
    vendor: "LEDVANCE",
    description: "SMART+ Filament Classic A 52 E27 Amber dimmable",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false }),
    ],
});
