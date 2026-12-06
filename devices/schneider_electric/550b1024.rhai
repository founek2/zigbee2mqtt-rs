// Schneider Electric 550B1024 — Temperature & humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "550B1024").

device(#{
    zigbee_model: ["CCT593011_AS"],
    model: "550B1024",
    vendor: "Schneider Electric",
    description: "Temperature & humidity sensor",
    ota: true,

    exposes: [
        e::battery(),
        e::temperature(),
        e::humidity(),
    ],

    from_zigbee: [fz::humidity(), fz::temperature(), fz::battery()],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("msRelativeHumidity", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::report("msRelativeHumidity", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
    ],
});
