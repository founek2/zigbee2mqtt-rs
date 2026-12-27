// Dawon DNS TH-110-ZB — IoT SMART temperature and humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/dawon_dns.ts, "TH-110-ZB").

device(#{
    zigbee_model: ["ZB30C2"],
    model: "TH-110-ZB",
    vendor: "Dawon DNS",
    description: "IoT SMART temperature and humidity sensor",

    exposes: [
        e::battery(),
        e::temperature(),
        e::humidity(),
    ],

    from_zigbee: [fz::humidity(), fz::temperature(), fz::battery(#{ dont_divide_percentage: true })],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("msRelativeHumidity", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        reporting::temperature(#{ endpoint: 1 }),
        zcl::read("msTemperatureMeasurement", ["measuredValue"], #{ endpoint: 1 }),
        reporting::humidity(#{ endpoint: 1 }),
        zcl::read("msRelativeHumidity", ["measuredValue"], #{ endpoint: 1 }),
        reporting::battery_voltage(#{ endpoint: 1 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1, min: 30, max: 21600, change: 1 }),
    ],
});
