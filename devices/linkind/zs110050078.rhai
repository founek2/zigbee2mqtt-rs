// Linkind ZS110050078 — Door/window Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/linkind.ts, "ZS110050078").

device(#{
    zigbee_model: ["ZB-DoorSensor-D0003"],
    model: "ZS110050078",
    vendor: "Linkind",
    description: "Door/window Sensor",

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
    ],
});
