// Iris 3320-L — Contact and temperature sensor
// Port of the zigbee-herdsman-converters definition (src/devices/iris.ts, "3320-L").

device(#{
    zigbee_model: ["3320-L"],
    model: "3320-L",
    vendor: "Iris",
    description: "Contact and temperature sensor",

    exposes: [
        e::contact(),
        e::battery_low(),
        e::temperature(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::temperature(), fz::battery(#{ voltage_to_percentage: "3V_2100" })],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        reporting::temperature(#{ endpoint: 1 }),
        reporting::battery_voltage(#{ endpoint: 1 }),
    ],
});
