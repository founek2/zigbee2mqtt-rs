// ORVIBO ST20 — Temperature & humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "ST20").

device(#{
    zigbee_model: ["b467083cfc864f5e826459e5d8ea6079"],
    model: "ST20",
    vendor: "ORVIBO",
    description: "Temperature & humidity sensor",

    exposes: [
        e::humidity(),
        e::temperature(),
        e::battery(),
    ],

    from_zigbee: [fz::humidity(), fz::temperature(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } })],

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
