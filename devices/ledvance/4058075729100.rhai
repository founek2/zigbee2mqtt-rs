// LEDVANCE 4058075729100 — SMART+ Classic P40 E14 dimmable white
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075729100").

device(#{
    zigbee_model: ["P40 DIM T"],
    model: "4058075729100",
    vendor: "LEDVANCE",
    description: "SMART+ Classic P40 E14 dimmable white",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false }),
    ],
});
