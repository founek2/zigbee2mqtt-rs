// LEDVANCE 4058075729063 — SMART+ Classic B40 E14 dimmable white
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075729063").

device(#{
    zigbee_model: ["B40 DIM T"],
    model: "4058075729063",
    vendor: "LEDVANCE",
    description: "SMART+ Classic B40 E14 dimmable white",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false }),
    ],
});
