// Leedarson M350STW1 — LED PAR16 50 GU10
// Port of the zigbee-herdsman-converters definition (src/devices/leedarson.ts, "M350STW1").

device(#{
    zigbee_model: ["M350ST-W1R-01", "A470S-A7R-04"],
    model: "M350STW1",
    vendor: "Leedarson",
    description: "LED PAR16 50 GU10",

    extend: [
        light(),
    ],
});
