// Heiman HS3AQ — Smart air quality monitor
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS3AQ").

device(#{
    zigbee_model: ["HS3AQ-EFA-3.0"],
    model: "HS3AQ",
    vendor: "Heiman",
    description: "Smart air quality monitor",

    exposes: [
        e::co2(),
        e::battery(),
        e::humidity(),
        e::temperature(),
    ],

    from_zigbee: [fz::co2(), fz::humidity(), fz::battery(), fz::temperature()],
    poll: [#{ interval: 86400, actions: [zcl::write_local_time(1)] }],

    configure: [
        zcl::bind("msRelativeHumidity", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("msCO2", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 1, 300, 10, #{ endpoint: 1 }),
        zcl::report("msRelativeHumidity", "measuredValue", 1, 300, 10, #{ endpoint: 1 }),
        zcl::report("msCO2", "measuredValue", 5, 300, 5e-05, #{ endpoint: 1 }),
    ],
});
