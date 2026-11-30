// databyte.ch ED2004-012 — Panda 1 - wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/databyte.ts, "ED2004-012").

device(#{
    zigbee_model: ["DTB-ED2004-012"],
    model: "ED2004-012",
    vendor: "databyte.ch",
    description: "Panda 1 - wall switch",

    extend: [
        on_off(),
    ],
});
