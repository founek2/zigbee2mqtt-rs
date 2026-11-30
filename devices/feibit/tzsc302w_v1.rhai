// Feibit TZSC302W-V1 — Dimmer Switch
// Port of the zigbee-herdsman-converters definition (src/devices/feibit.ts, "TZSC302W-V1").

device(#{
    zigbee_model: ["FB56+ZSC02KJ1.0"],
    model: "TZSC302W-V1",
    vendor: "Feibit",
    description: "Dimmer Switch",

    extend: [
        light(#{ power_on_behavior: false }),
    ],
});
