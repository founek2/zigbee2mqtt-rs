// Sylvania 74388 — Smart+ contact and temperature sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sylvania.ts, "74388").

device(#{
    zigbee_model: ["Contact Sensor-A"],
    model: "74388",
    vendor: "Sylvania",
    description: "Smart+ contact and temperature sensor",

    exposes: [
        e::contact(),
        e::battery(),
        e::battery_low(),
        e::tamper(),
        e::temperature(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::temperature(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 2800 } })],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        reporting::battery_voltage(#{ endpoint: 1 }),
        reporting::temperature(#{ endpoint: 1 }),
    ],
});
