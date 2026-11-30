// eWeLink CK-TLSR8656-SS5-02(7014) — Temperature & humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/ewelink.ts, "CK-TLSR8656-SS5-02(7014)").

device(#{
    zigbee_model: ["CK-TLSR8656-SS5-02(7014)"],
    model: "CK-TLSR8656-SS5-02(7014)",
    vendor: "eWeLink",
    description: "Temperature & humidity sensor",

    extend: [
        temperature(),
        humidity(),
        battery(),
    ],
});
