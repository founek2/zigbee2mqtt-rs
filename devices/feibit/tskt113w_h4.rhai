// Feibit TSKT113W-H4 — In-wall Power plug
// Port of the zigbee-herdsman-converters definition (src/devices/feibit.ts, "TSKT113W-H4").

device(#{
    zigbee_model: ["FEB56-STK2AYS1.1"],
    model: "TSKT113W-H4",
    vendor: "Feibit",
    description: "In-wall Power plug",

    extend: [
        on_off(#{ power_on_behavior: false }),
    ],
});
