// Müller Licht 404017 — Smart power strip
// Port of the zigbee-herdsman-converters definition (src/devices/muller_licht.ts, "404017").

device(#{
    zigbee_model: ["Smart Socket"],
    model: "404017",
    vendor: "Müller Licht",
    description: "Smart power strip",

    extend: [
        on_off(),
    ],
});
