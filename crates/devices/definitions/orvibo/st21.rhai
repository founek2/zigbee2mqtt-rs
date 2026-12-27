// ORVIBO ST21 — Temperature & humidity Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "ST21").

device(#{
    zigbee_model: ["888a434f3cfc47f29ec4a3a03e9fc442"],
    model: "ST21",
    vendor: "ORVIBO",
    description: "Temperature & humidity Sensor",

    exposes: [
        e::temperature(),
        e::humidity(),
        e::battery(),
    ],

    from_zigbee: [fz::temperature(), fz::humidity(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } })],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("msRelativeHumidity", #{ endpoint: 2 }),
        zcl::bind("genPowerCfg", #{ endpoint: 2 }),
        reporting::temperature(#{ endpoint: 1 }),
        reporting::humidity(#{ endpoint: 2 }),
        reporting::battery_voltage(#{ endpoint: 2 }),
        reporting::battery_percentage_remaining(#{ endpoint: 2 }),
    ],
});
