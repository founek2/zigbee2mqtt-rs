// Bosch ISW-ZPR1-WP13 — Motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/bosch.ts, "ISW-ZPR1-WP13").

device(#{
    zigbee_model: ["ISW-ZPR1-WP13"],
    model: "ISW-ZPR1-WP13",
    vendor: "Bosch",
    description: "Motion sensor",

    exposes: [
        e::temperature(),
        e::battery(),
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::temperature(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } }), fz::ias_occupancy_alarm_1()],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 5 }),
        zcl::bind("genPowerCfg", #{ endpoint: 5 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 5 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 5 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 5 }),
    ],
});
