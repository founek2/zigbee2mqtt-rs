// Müller Licht 45391 — Smart power strip
// Port of the zigbee-herdsman-converters definition (src/devices/muller_licht.ts, "45391").

device(#{
    zigbee_model: ["tint smart power strip"],
    model: "45391",
    vendor: "Müller Licht",
    description: "Smart power strip",

    extend: [
        on_off(),
    ],
});
