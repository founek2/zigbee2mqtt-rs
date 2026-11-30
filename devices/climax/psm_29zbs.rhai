// Climax PSM-29ZBS — Power plug
// Port of the zigbee-herdsman-converters definition (src/devices/climax.ts, "PSM-29ZBS").

device(#{
    zigbee_model: ["PSMP5_00.00.03.12TC"],
    model: "PSM-29ZBS",
    vendor: "Climax",
    description: "Power plug",

    extend: [
        on_off(#{ power_on_behavior: false }),
        electricity_meter(#{ current: false, voltage: false }),
    ],
});
