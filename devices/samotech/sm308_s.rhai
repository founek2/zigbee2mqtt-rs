// Samotech SM308-S — Zigbee in wall smart switch
// Port of the zigbee-herdsman-converters definition (src/devices/samotech.ts, "SM308-S").

device(#{
    zigbee_model: ["SM308-S"],
    model: "SM308-S",
    vendor: "Samotech",
    description: "Zigbee in wall smart switch",

    extend: [
        on_off(),
        sunricher::external_switch_type(),
    ],
});
