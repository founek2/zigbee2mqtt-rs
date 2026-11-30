// Develco MOSZB-130 — Motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/develco.ts, "MOSZB-130").

device(#{
    zigbee_model: ["MOSZB-130"],
    model: "MOSZB-130",
    vendor: "Develco",
    description: "Motion sensor",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1()],
});
