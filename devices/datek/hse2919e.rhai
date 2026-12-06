// Datek HSE2919E — Eva water leak sensor
// Port of the zigbee-herdsman-converters definition (src/devices/datek.ts, "HSE2919E").

device(#{
    zigbee_model: ["Water Sensor"],
    model: "HSE2919E",
    vendor: "Datek",
    description: "Eva water leak sensor",
    endpoints: #{ "default": 1 },

    exposes: [
        e::battery(),
        e::battery_low(),
        e::temperature(),
        e::water_leak(),
        e::tamper(),
    ],

    from_zigbee: [fz::temperature(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } }), fz::ias_enroll(), fz::ias_water_leak_alarm_1(), fz::ias_water_leak_alarm_1_report()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("ssIasZone", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::read("ssIasZone", ["iasCieAddr", "zoneState", "zoneId"], #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 2 }),
    ],
});
