// SmartThings 7ZA-A806ST-Q1R — Smart bulb
// Port of the zigbee-herdsman-converters definition (src/devices/smartthings.ts, "7ZA-A806ST-Q1R").

device(#{
    zigbee_model: ["ZBT-DIMLight-GLS0044"],
    model: "7ZA-A806ST-Q1R",
    vendor: "SmartThings",
    description: "Smart bulb",

    extend: [
        light(),
    ],
});
