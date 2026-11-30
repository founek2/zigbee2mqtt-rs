// Heiman HS3DS — Door sensor
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS3DS").

device(#{
    zigbee_model: ["DoorSensor-N", "DoorSensor-N-3.0"],
    model: "HS3DS",
    vendor: "Heiman",
    description: "Door sensor",

    exposes: [
        e::contact(),
        e::battery(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
