// Immax 07043M — Motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/immax.ts, "07043M").

device(#{
    zigbee_model: ["Motion-Sensor-ZB3.0"],
    model: "07043M",
    vendor: "Immax",
    description: "Motion sensor",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1(), fz::battery()],
});
