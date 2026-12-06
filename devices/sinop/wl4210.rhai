// Sinopé WL4210 — Zigbee smart water leak detector with external sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sinope.ts, "WL4210").

device(#{
    zigbee_model: ["WL4210"],
    model: "WL4210",
    vendor: "Sinopé",
    description: "Zigbee smart water leak detector with external sensor",

    exposes: [
        e::water_leak(),
        e::battery_low(),
        e::temperature(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_water_leak_alarm_1(), fz::temperature(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 600, 65000, 100, #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryAlarmState", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryAlarmState"], #{ endpoint: 1 }),
    ],
});
