// JIAWEN JW-A04-CT — LED strip light controller
// Port of the zigbee-herdsman-converters definition (src/devices/jiawen.ts, "JW-A04-CT").

device(#{
    zigbee_model: ["FB56-ZBW02KU1.5"],
    model: "JW-A04-CT",
    vendor: "JIAWEN",
    description: "LED strip light controller",

    extend: [
        light(),
    ],
});
