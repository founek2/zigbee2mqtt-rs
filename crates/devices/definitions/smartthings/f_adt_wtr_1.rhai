// SmartThings F-ADT-WTR-1 — ADT water leak detector
// Port of the zigbee-herdsman-converters definition (src/devices/smartthings.ts, "F-ADT-WTR-1").

device(#{
    zigbee_model: ["F-ADT-WTR-1"],
    model: "F-ADT-WTR-1",
    vendor: "SmartThings",
    description: "ADT water leak detector",

    exposes: [
        e::temperature(),
        e::water_leak(),
        e::battery_low(),
        e::battery(),
    ],

    from_zigbee: [fz::temperature(), fz::ias_water_leak_alarm_1(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } })],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        reporting::temperature(#{ endpoint: 1 }),
        reporting::battery_voltage(#{ endpoint: 1 }),
    ],
});
