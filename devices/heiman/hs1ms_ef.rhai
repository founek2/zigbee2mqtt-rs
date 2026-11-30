// Heiman HS1MS-EF — Smart motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS1MS-EF").

device(#{
    zigbee_model: ["TY0202"],
    model: "HS1MS-EF",
    vendor: "Heiman",
    description: "Smart motion sensor",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1()],
});
