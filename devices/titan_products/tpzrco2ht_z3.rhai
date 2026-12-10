// Titan Products TPZRCO2HT-Z3 — Room CO2, humidity & temperature sensor
// Port of the zigbee-herdsman-converters definition (src/devices/titan_products.ts, "TPZRCO2HT-Z3").

device(#{
    zigbee_model: ["TPZRCO2HT-Z3", "TPZRCO2HT-Z3/L"],
    model: "TPZRCO2HT-Z3",
    vendor: "Titan Products",
    description: "Room CO2, humidity & temperature sensor",

    exposes: [
        e::battery_voltage(),
        e::battery_low(),
        e::humidity(),
        e::temperature(),
        e::co2(),
    ],

    from_zigbee: [fz::battery(), fz::humidity(), fz::temperature(), fz::co2()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("msCO2", #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::bind("msRelativeHumidity", #{ endpoint: 2 }),
    ],
});
