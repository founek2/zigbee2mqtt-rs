// Heiman HS1DS — Door sensor
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS1DS").

device(#{
    zigbee_model: ["DoorSensor-EM", "DoorSensor-EF-3.0"],
    model: "HS1DS",
    vendor: "Heiman",
    description: "Door sensor",

    exposes: [
        e::contact(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
