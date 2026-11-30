// iHORN LH-990ZB — PIR motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/ihorn.ts, "LH-990ZB").

device(#{
    zigbee_model: ["TI0001 "],
    model: "LH-990ZB",
    vendor: "iHORN",
    description: "PIR motion sensor",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1()],
});
