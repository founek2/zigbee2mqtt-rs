// Nue / 3A HGZB-02A — Smart light controller
// Port of the zigbee-herdsman-converters definition (src/devices/nue_3a.ts, "HGZB-02A").

device(#{
    zigbee_model: ["FNB56-ZSC01LX1.2", "FB56+ZSW05HG1.2", "FB56+ZSC04HG1.0"],
    model: "HGZB-02A",
    vendor: "Nue / 3A",
    description: "Smart light controller",

    extend: [
        light(#{ power_on_behavior: false }),
    ],
});
