// Sercomm SZ-PIR04N — PIR motion & temperature sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sercomm.ts, "SZ-PIR04N").

device(#{
    zigbee_model: ["SZ-PIR04N", "SZ-PIR04N_EU"],
    model: "SZ-PIR04N",
    vendor: "Sercomm",
    description: "PIR motion & temperature sensor",

    exposes: [
        e::occupancy(),
        e::tamper(),
        e::temperature(),
        e::battery(),
        e::battery_voltage(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1(), fz::temperature(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3200 } })],

    extend: [
        illuminance(),
    ],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
    ],
});
