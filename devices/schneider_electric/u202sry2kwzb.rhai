// Schneider Electric U202SRY2KWZB — Ulti 240V 9.1 A 2 gangs relay switch impress switch module, amber LED
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "U202SRY2KWZB").

device(#{
    zigbee_model: ["U202SRY2KWZB"],
    model: "U202SRY2KWZB",
    vendor: "Schneider Electric",
    description: "Ulti 240V 9.1 A 2 gangs relay switch impress switch module, amber LED",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 10], ["l2", 11]] }),
        on_off(#{ endpoint_names: ["l1", "l2"] }),
    ],
});
