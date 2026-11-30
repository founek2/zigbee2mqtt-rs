// Leedarson ZBT-DIMLight-GLS0800 — LED E27 warm white
// Port of the zigbee-herdsman-converters definition (src/devices/leedarson.ts, "ZBT-DIMLight-GLS0800").

device(#{
    zigbee_model: ["ZBT-DIMLight-GLS0800"],
    model: "ZBT-DIMLight-GLS0800",
    vendor: "Leedarson",
    description: "LED E27 warm white",

    extend: [
        light(),
    ],
});
