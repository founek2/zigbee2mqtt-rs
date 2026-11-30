// Schneider Electric U201SRY2KWZB — Ulti 240V 9.1 A 1 gang relay switch impress switch module, amber LED
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "U201SRY2KWZB").

device(#{
    zigbee_model: ["U201SRY2KWZB"],
    model: "U201SRY2KWZB",
    vendor: "Schneider Electric",
    description: "Ulti 240V 9.1 A 1 gang relay switch impress switch module, amber LED",

    extend: [
        on_off(),
    ],
});
