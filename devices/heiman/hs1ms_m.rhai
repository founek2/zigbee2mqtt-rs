// Heiman HS1MS-M — Smart motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS1MS-M").

device(#{
    zigbee_model: ["PIR_TPV16"],
    model: "HS1MS-M",
    vendor: "Heiman",
    description: "Smart motion sensor",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1()],
});
