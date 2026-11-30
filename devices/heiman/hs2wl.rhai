// Heiman HS2WL — Water leakage sensor
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS2WL").

device(#{
    zigbee_model: ["WaterSensor2-EF-3.0"],
    model: "HS2WL",
    vendor: "Heiman",
    description: "Water leakage sensor",

    extend: [
        ias_zone_alarm(#{ zone_type: "water_leak", zone_attributes: ["alarm_1"] }),
        temperature(),
        battery(#{ low_status: true }),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::read("msTemperatureMeasurement", ["measuredValue"], #{ endpoint: 1 }),
    ],
});
