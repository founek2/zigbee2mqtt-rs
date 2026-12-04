// Aqara HLQDQ01LM — Smart LED controller
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.light.cbacn1").

device(#{
    zigbee_model: ["lumi.light.cbacn1"],
    model: "HLQDQ01LM",
    vendor: "Aqara",
    description: "Smart LED controller",
    ota: true,

    extend: [
        light(),
        lumi::zigbee_ota(),
    ],
});
