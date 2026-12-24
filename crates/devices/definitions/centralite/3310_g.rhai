// Centralite 3310-G — Temperature and humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/centralite.ts, "3310-G").

import "local";

device(#{
    zigbee_model: ["3310-G"],
    model: "3310-G",
    vendor: "Centralite",
    description: "Temperature and humidity sensor",

    exposes: [
        e::temperature(),
        e::humidity(),
        e::battery(),
    ],

    from_zigbee: [
        fz::temperature(),
        local::fz_d3310_humidity(),
        fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } }),
    ],

    extend: [
        custom_cluster("manuSpecificCentraliteHumidity", 64581, #{ "measuredValue": #{ id: 0, type: 33, write: true, max: 65535 } }, #{ manufacturer_code: 4174 }),
    ],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("manuSpecificCentraliteHumidity", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::report("manuSpecificCentraliteHumidity", "measuredValue", 10, 3600, 10, #{ manufacturer_code: 0x104e, endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
    ],
});
