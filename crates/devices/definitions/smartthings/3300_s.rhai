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
        reporting::temperature(#{ endpoint: 1 }),
        reporting::battery_voltage(#{ endpoint: 1 }),
    ],
});
