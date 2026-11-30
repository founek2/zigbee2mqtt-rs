// Perenio PECWS01 — Door sensor
// Port of the zigbee-herdsman-converters definition (src/devices/perenio.ts, "PECWS01").

device(#{
    zigbee_model: ["ZHA-DoorLockSensor"],
    model: "PECWS01",
    vendor: "Perenio",
    description: "Door sensor",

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
