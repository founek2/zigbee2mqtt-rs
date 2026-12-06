// SmartThings STS-IRM-250 — Motion sensor (2016 model)
// Port of the zigbee-herdsman-converters definition (src/devices/smartthings.ts, "STS-IRM-250").

device(#{
    zigbee_model: ["motionv4"],
    model: "STS-IRM-250",
    vendor: "SmartThings",
    description: "Motion sensor (2016 model)",

    exposes: [
        e::temperature(),
        e::occupancy(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::temperature(), fz::ias_occupancy_alarm_2(), fz::ias_occupancy_alarm_1(), fz::battery(#{ voltage_to_percentage: "3V_1500_2800" })],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::set_power_source("Battery"),
    ],
});
