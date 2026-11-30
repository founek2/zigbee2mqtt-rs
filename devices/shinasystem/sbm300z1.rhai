// ShinaSystem SBM300Z1 — SiHAS IOT smart switch 1 gang
// Port of the zigbee-herdsman-converters definition (src/devices/shinasystem.ts, "SBM300Z1").

device(#{
    zigbee_model: ["SBM300Z1"],
    model: "SBM300Z1",
    vendor: "ShinaSystem",
    description: "SiHAS IOT smart switch 1 gang",

    extend: [
        on_off(#{ power_on_behavior: false }),
    ],
});
