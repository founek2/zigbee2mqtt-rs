// Lupus 12126 — 1 channel relay
// Port of the zigbee-herdsman-converters definition (src/devices/lupus.ts, "12126").

device(#{
    zigbee_model: ["PRS3CH1_00.00.05.10TC", "PRS3CH1_00.00.05.11TC"],
    model: "12126",
    vendor: "Lupus",
    description: "1 channel relay",
    ota: true,

    extend: [
        on_off(#{ power_on_behavior: false }),
    ],
});
