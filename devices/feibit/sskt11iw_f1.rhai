// Feibit SSKT11IW-F1 — Power plug
// Port of the zigbee-herdsman-converters definition (src/devices/feibit.ts, "SSKT11IW-F1").

device(#{
    zigbee_model: ["FEB61-SKT1IFB1.2"],
    model: "SSKT11IW-F1",
    vendor: "Feibit",
    description: "Power plug",

    extend: [
        on_off(#{ power_on_behavior: false }),
    ],
});
