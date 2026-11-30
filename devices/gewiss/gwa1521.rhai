// Gewiss GWA1521 — Switch actuator 1 channel with input
// Port of the zigbee-herdsman-converters definition (src/devices/gewiss.ts, "GWA1521").

device(#{
    zigbee_model: ["GWA1521_Actuator_1_CH_PF"],
    model: "GWA1521",
    vendor: "Gewiss",
    description: "Switch actuator 1 channel with input",

    extend: [
        on_off(),
    ],
});
