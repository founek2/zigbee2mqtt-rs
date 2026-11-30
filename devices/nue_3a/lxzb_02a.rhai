// Nue / 3A LXZB-02A — Smart light controller
// Port of the zigbee-herdsman-converters definition (src/devices/nue_3a.ts, "LXZB-02A").

device(#{
    zigbee_model: ["LXN56-DC27LX1.1", "LXN56-DS27LX1.1", "LXN56-DS27LX1.3"],
    model: "LXZB-02A",
    vendor: "Nue / 3A",
    description: "Smart light controller",

    extend: [
        light(#{ power_on_behavior: false }),
    ],
});
