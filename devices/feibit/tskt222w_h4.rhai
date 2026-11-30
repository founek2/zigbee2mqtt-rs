// Feibit TSKT222W-H4 — Power Socket with Metering
// Port of the zigbee-herdsman-converters definition (src/devices/feibit.ts, "TSKT222W-H4").

device(#{
    zigbee_model: ["FTB56+SKT22HY1.1"],
    model: "TSKT222W-H4",
    vendor: "Feibit",
    description: "Power Socket with Metering",

    extend: [
        on_off(),
        electricity_meter(),
    ],
});
