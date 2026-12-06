// ORVIBO ST21 — Temperature & humidity Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "ST21").

device(#{
    zigbee_model: ["888a434f3cfc47f29ec4a3a03e9fc442"],
    model: "ST21",
    vendor: "ORVIBO",
    description: "Temperature & humidity Sensor",

    exposes: [
        e::temperature(),
        e::humidity(),
        e::battery(),
    ],

    from_zigbee: [fz::temperature(), fz::humidity(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } })],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("msRelativeHumidity", #{ endpoint: 2 }),
        zcl::bind("genPowerCfg", #{ endpoint: 2 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::report("msRelativeHumidity", "measuredValue", 10, 3600, 100, #{ endpoint: 2 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 2 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 2 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 2 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 2 }),
    ],
});
