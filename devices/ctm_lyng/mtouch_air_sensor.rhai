// CTM Lyng mTouch_Air_Sensor — Air Sensor, temperature & humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/ctm.ts, "mTouch_Air_Sensor").

device(#{
    zigbee_model: ["Air Sensor"],
    model: "mTouch_Air_Sensor",
    vendor: "CTM Lyng",
    description: "Air Sensor, temperature & humidity sensor",

    exposes: [
        e::battery(),
        e::temperature(),
        e::humidity(),
    ],

    from_zigbee: [fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3200 } }), fz::temperature(), fz::humidity()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("msRelativeHumidity", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::read("msTemperatureMeasurement", ["measuredValue"], #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::read("msRelativeHumidity", ["measuredValue"], #{ endpoint: 1 }),
        zcl::report("msRelativeHumidity", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
    ],
});
