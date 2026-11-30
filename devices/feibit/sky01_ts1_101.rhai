// Feibit SKY01-TS1-101 — Smart light switch - 1 gang
// Port of the zigbee-herdsman-converters definition (src/devices/feibit.ts, "SKY01-TS1-101").

device(#{
    zigbee_model: ["FB56+ZSW1GKJ2.3"],
    model: "SKY01-TS1-101",
    vendor: "Feibit",
    description: "Smart light switch - 1 gang",

    extend: [
        on_off(),
    ],
});
