// CASAIA CTHS-317-ET — Remote temperature probe on cable
// Port of the zigbee-herdsman-converters definition (src/devices/casaia.ts, "CTHS-317-ET").

device(#{
    zigbee_model: ["CTHS317ET"],
    model: "CTHS-317-ET",
    vendor: "CASAIA",
    description: "Remote temperature probe on cable",

    exposes: [
        e::temperature(),
        e::battery_low(),
        e::battery(),
    ],

    from_zigbee: [fz::temperature(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } })],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 3 }),
        zcl::bind("genPowerCfg", #{ endpoint: 3 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 3 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 3 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 3 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 3 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 3 }),
    ],
});
