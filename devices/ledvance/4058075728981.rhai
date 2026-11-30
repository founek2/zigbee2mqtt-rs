// LEDVANCE 4058075728981 — SMART+ Classic A E27 dimmable white
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4058075728981").

device(#{
    zigbee_model: ["A60 DIM T"],
    model: "4058075728981",
    vendor: "LEDVANCE",
    description: "SMART+ Classic A E27 dimmable white",
    ota: true,

    extend: [
        ledvance_light(#{ power_on_behavior: false }),
    ],
});
