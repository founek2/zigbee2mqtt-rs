// OSRAM AC01353010G — SMART+ Motion Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "AC01353010G").

device(#{
    zigbee_model: ["Motion Sensor-A"],
    model: "AC01353010G",
    vendor: "OSRAM",
    description: "SMART+ Motion Sensor",

    exposes: [
        e::temperature(),
        e::occupancy(),
        e::battery(),
        e::battery_voltage(),
        e::battery_low(),
    ],

    from_zigbee: [fz::temperature(), fz::ias_occupancy_only_alarm_2(), fz::battery(#{ voltage_to_percentage: #{ min: 2100, max: 3000 } })],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryAlarmState", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryAlarmState"], #{ endpoint: 1 }),
    ],
});
