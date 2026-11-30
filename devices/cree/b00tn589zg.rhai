// CREE B00TN589ZG — Connected bulb
// Port of the zigbee-herdsman-converters definition (src/devices/cree.ts, "B00TN589ZG").

device(#{
    zigbee_model: ["Connected A-19 60W Equivalent ", "Connected A-19 60W Equivalent   "],
    model: "B00TN589ZG",
    vendor: "CREE",
    description: "Connected bulb",

    extend: [
        light(),
    ],
});
