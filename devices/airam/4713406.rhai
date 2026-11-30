// Airam 4713406 — GU10 spot 4.8W 2700K 385lm
// Port of the zigbee-herdsman-converters definition (src/devices/airam.ts, "4713406").

device(#{
    zigbee_model: ["Dimmable-GU10-4713404"],
    model: "4713406",
    vendor: "Airam",
    description: "GU10 spot 4.8W 2700K 385lm",

    extend: [
        light(),
    ],
});
