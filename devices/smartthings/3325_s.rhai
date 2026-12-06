// SmartThings 3325-S — Motion sensor (2015 model)
// Port of the zigbee-herdsman-converters definition (src/devices/smartthings.ts, "3325-S").

device(#{
    zigbee_model: ["3325-S"],
    model: "3325-S",
    vendor: "SmartThings",
    description: "Motion sensor (2015 model)",

    exposes: [
        e::temperature(),
        e::occupancy(),
        e::battery(),
        e::tamper(),
    ],

    from_zigbee: [fz::temperature(), fz::ias_occupancy_alarm_2(), fz::battery(#{ voltage_to_percentage: "3V_2100" })],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
    ],
});
