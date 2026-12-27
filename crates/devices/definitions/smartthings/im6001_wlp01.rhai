// SmartThings IM6001-WLP01 — Water leak sensor (2018 model)
// Port of the zigbee-herdsman-converters definition (src/devices/smartthings.ts, "IM6001-WLP01").

device(#{
    zigbee_model: ["water"],
    model: "IM6001-WLP01",
    vendor: "SmartThings",
    description: "Water leak sensor (2018 model)",

    exposes: [
        e::temperature(),
        e::water_leak(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
        e::voltage(),
    ],

    from_zigbee: [fz::temperature(), fz::ias_water_leak_alarm_1(), fz::battery(), fz::ias_water_leak_alarm_1_report()],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        reporting::temperature(#{ endpoint: 1 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1 }),
    ],
});
