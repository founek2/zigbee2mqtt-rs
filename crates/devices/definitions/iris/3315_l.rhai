// Iris 3315-L — Water sensor
// Port of the zigbee-herdsman-converters definition (src/devices/iris.ts, "3315-L").

device(#{
    zigbee_model: ["3315-L"],
    model: "3315-L",
    vendor: "Iris",
    description: "Water sensor",

    exposes: [
        e::temperature(),
        e::water_leak(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::temperature(), fz::ias_water_leak_alarm_1(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } })],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        reporting::temperature(#{ endpoint: 1 }),
        reporting::battery_voltage(#{ endpoint: 1 }),
    ],
});
