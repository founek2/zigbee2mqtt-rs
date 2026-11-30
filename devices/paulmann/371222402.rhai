// Paulmann 371222402 — Puric pane pendant light 6x6W dimmable
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "371222402").

device(#{
    zigbee_model: ["371222402"],
    model: "371222402",
    vendor: "Paulmann",
    description: "Puric pane pendant light 6x6W dimmable",

    extend: [
        light(),
    ],
});
