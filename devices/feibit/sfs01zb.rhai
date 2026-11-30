// Feibit SFS01ZB — Power plug
// Port of the zigbee-herdsman-converters definition (src/devices/feibit.ts, "SFS01ZB").

device(#{
    zigbee_model: ["FB56+SKT14AL2.1", "FTB56+SKT1BCW1.0"],
    model: "SFS01ZB",
    vendor: "Feibit",
    description: "Power plug",

    extend: [
        on_off(#{ power_on_behavior: false }),
    ],
});
