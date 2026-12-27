// OWON THS317 — Temperature and humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/owon.ts, "THS317").

device(#{
    zigbee_model: ["THS317"],
    model: "THS317",
    vendor: "OWON",
    description: "Temperature and humidity sensor",

    exposes: [
        e::battery(),
        e::temperature(),
        e::humidity(),
    ],

    from_zigbee: [fz::temperature(), fz::humidity(), fz::battery()],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 2 }),
        zcl::bind("msRelativeHumidity", #{ endpoint: 2 }),
        zcl::bind("genPowerCfg", #{ endpoint: 2 }),
        reporting::temperature(#{ endpoint: 2 }),
        reporting::humidity(#{ endpoint: 2 }),
        reporting::battery_voltage(#{ endpoint: 2 }),
        reporting::battery_percentage_remaining(#{ endpoint: 2 }),
        zcl::set_power_source("Battery"),
    ],
});
