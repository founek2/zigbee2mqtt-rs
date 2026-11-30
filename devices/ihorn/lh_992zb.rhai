// iHORN LH-992ZB — Motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/ihorn.ts, "LH-992ZB").

device(#{
    zigbee_model: ["113C"],
    model: "LH-992ZB",
    vendor: "iHORN",
    description: "Motion sensor",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1()],
});
