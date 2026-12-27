// Akuvox M423-9E — Smart temperature & humidity Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/akuvox.ts, "M423-9E").

device(#{
    fingerprint: [
        #{ model_id: "TS0201", manufacturer_name: "_TYZB01_ujfk3xd9" },
    ],
    model: "M423-9E",
    vendor: "Akuvox",
    description: "Smart temperature & humidity Sensor",

    exposes: [
        e::battery(),
        e::temperature(),
        e::humidity(),
    ],

    from_zigbee: [fz::temperature(), fz::humidity(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } })],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::bind("msRelativeHumidity", #{ endpoint: 2 }),
        reporting::temperature(#{ endpoint: 1 }),
        reporting::humidity(#{ endpoint: 2 }),
        reporting::battery_voltage(#{ endpoint: 1 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1 }),
    ],
});
