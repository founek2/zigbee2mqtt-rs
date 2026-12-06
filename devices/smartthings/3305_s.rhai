// SmartThings 3305-S — Motion sensor (2014 model)
// Port of the zigbee-herdsman-converters definition (src/devices/smartthings.ts, "3305-S").

device(#{
    zigbee_model: ["3305-S", "3305"],
    model: "3305-S",
    vendor: "SmartThings",
    description: "Motion sensor (2014 model)",

    exposes: [
        e::temperature(),
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::temperature(), fz::ias_occupancy_alarm_2(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } })],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
    ],
});
