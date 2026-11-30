// Paul Neuhaus 100.425.90 — Q-PLUG adapter plug with night orientation light
// Port of the zigbee-herdsman-converters definition (src/devices/paul_neuhaus.ts, "100.425.90").

device(#{
    zigbee_model: ["NLG-plug"],
    model: "100.425.90",
    vendor: "Paul Neuhaus",
    description: "Q-PLUG adapter plug with night orientation light",

    extend: [
        on_off(),
    ],
});
