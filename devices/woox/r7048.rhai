// Woox R7048 — Smart humidity & temperature sensor
// Port of the zigbee-herdsman-converters definition (src/devices/woox.ts, "R7048").

device(#{
    fingerprint: [
        #{ model_id: "TS0201", manufacturer_name: "_TZ3000_rusu2vzb" },
        #{ model_id: "TS0201", manufacturer_name: "_TZ3000_amqudjr0" },
    ],
    model: "R7048",
    vendor: "Woox",
    description: "Smart humidity & temperature sensor",

    exposes: [
        e::battery(),
        e::temperature(),
        e::humidity(),
        e::battery_voltage(),
    ],

    from_zigbee: [fz::battery(), fz::temperature(), fz::humidity()],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("msRelativeHumidity", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::report("msRelativeHumidity", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
