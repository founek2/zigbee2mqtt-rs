// Centralite 3323-G — Micro-door sensor
// Port of the zigbee-herdsman-converters definition (src/devices/centralite.ts, "3323-G").

device(#{
    zigbee_model: ["3323-G"],
    model: "3323-G",
    vendor: "Centralite",
    description: "Micro-door sensor",

    exposes: [
        e::contact(),
        e::battery_low(),
        e::tamper(),
        e::temperature(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::temperature()],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
    ],
});
