// Heiman HS1HT — Smart temperature & humidity Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS1HT").

device(#{
    zigbee_model: ["HT-EM", "TH-EM", "TH-T_V14"],
    model: "HS1HT",
    vendor: "Heiman",
    description: "Smart temperature & humidity Sensor",
    white_label: [
        #{ vendor: "Ferguson", model: "TH-T_V14" },
    ],

    exposes: [
        e::battery(),
        e::temperature(),
        e::humidity(),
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
