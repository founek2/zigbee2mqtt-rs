// Iris 3326-L — Motion and temperature sensor
// Port of the zigbee-herdsman-converters definition (src/devices/iris.ts, "3326-L").

device(#{
    zigbee_model: ["3326-L"],
    model: "3326-L",
    vendor: "Iris",
    description: "Motion and temperature sensor",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::temperature(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_2(), fz::temperature(), fz::battery(#{ voltage_to_percentage: "3V_2100" })],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
    ],
});
