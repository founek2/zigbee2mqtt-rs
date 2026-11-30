// iHORN LH-990F — PIR motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/ihorn.ts, "LH-990F").

device(#{
    zigbee_model: ["HORN-PIR--A3.9-E"],
    model: "LH-990F",
    vendor: "iHORN",
    description: "PIR motion sensor",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1()],
});
