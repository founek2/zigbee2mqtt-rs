// Leedarson 8A-SS-BA-H0 — Motion Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/leedarson.ts, "8A-SS-BA-H0").

device(#{
    zigbee_model: ["ZB-MotionSensor-S0000"],
    model: "8A-SS-BA-H0",
    vendor: "Leedarson",
    description: "Motion Sensor",

    exposes: [
        e::battery(),
        e::occupancy(),
    ],

    from_zigbee: [fz::battery(), fz::ias_occupancy_alarm_1()],
});
