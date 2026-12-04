// Centralite 3328-G — 3-Series micro motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/centralite.ts, "3328-G").

device(#{
    zigbee_model: ["3328-G"],
    model: "3328-G",
    vendor: "Centralite",
    description: "3-Series micro motion sensor",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
        e::temperature(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_2(), fz::temperature()],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
    ],
});
