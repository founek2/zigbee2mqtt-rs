// SmartThings STSS-IRM-001 — Motion sensor (2013 model)
// Port of the zigbee-herdsman-converters definition (src/devices/smartthings.ts, "STSS-IRM-001").

device(#{
    zigbee_model: ["PGC314"],
    model: "STSS-IRM-001",
    vendor: "SmartThings",
    description: "Motion sensor (2013 model)",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1()],
});
