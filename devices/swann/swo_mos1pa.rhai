// Swann SWO-MOS1PA — Motion and temperature sensor
// Port of the zigbee-herdsman-converters definition (src/devices/swann.ts, "SWO-MOS1PA").

device(#{
    zigbee_model: ["SWO-MOS1PA"],
    model: "SWO-MOS1PA",
    vendor: "Swann",
    description: "Motion and temperature sensor",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1()],
});
