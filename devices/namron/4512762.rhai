// Namron 4512762 — Zigbee Door Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512762").

device(#{
    zigbee_model: ["4512762"],
    model: "4512762",
    vendor: "Namron",
    description: "Zigbee Door Sensor",

    exposes: [
        e::contact(),
        e::battery(),
        e::battery_voltage(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::battery(), fz::ias_contact_alarm_1_report()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
    ],
});
