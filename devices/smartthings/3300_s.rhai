// SmartThings 3300-S — Door sensor
// Port of the zigbee-herdsman-converters definition (src/devices/smartthings.ts, "3300-S").

device(#{
    zigbee_model: ["3300-S"],
    model: "3300-S",
    vendor: "SmartThings",
    description: "Door sensor",

    exposes: [
        e::temperature(),
        e::contact(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::temperature(), fz::ias_contact_alarm_1_report(), fz::ias_contact_alarm_1(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } })],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
    ],
});
