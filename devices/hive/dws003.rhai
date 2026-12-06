// Hive DWS003 — Contact sensor
// Port of the zigbee-herdsman-converters definition (src/devices/hive.ts, "DWS003").

device(#{
    zigbee_model: ["DWS003"],
    model: "DWS003",
    vendor: "Hive",
    description: "Contact sensor",

    exposes: [
        e::temperature(),
        e::contact(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::temperature(), fz::ias_contact_alarm_1(), fz::battery()],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 6 }),
        zcl::bind("genPowerCfg", #{ endpoint: 6 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 6 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 6 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 6 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 6 }),
    ],
});
