// Sengled E1C-NB7 — Smart plug with energy tracker
// Port of the zigbee-herdsman-converters definition (src/devices/sengled.ts, "E1C-NB7").

device(#{
    zigbee_model: ["E1C-NB7"],
    model: "E1C-NB7",
    vendor: "Sengled",
    description: "Smart plug with energy tracker",

    extend: [
        on_off(#{ power_on_behavior: false }),
        electricity_meter(#{ cluster: "metering" }),
    ],
});
