// DIYRuZ DIYRuZ_Flower — Flower sensor
// Port of the zigbee-herdsman-converters definition (src/devices/diyruz.ts, "DIYRuZ_Flower").

device(#{
    zigbee_model: ["DIYRuZ_Flower"],
    model: "DIYRuZ_Flower",
    vendor: "DIYRuZ",
    description: "Flower sensor",
    endpoints: #{ bme: 1, ds: 2 },
    multi_endpoint: true,
    multi_endpoint_skip: ["humidity"],

    exposes: [
        e::numeric("soil_moisture", access::STATE).with_unit("%").with_description("Measured soil moisture value"),
        e::battery(),
        e::humidity(),
        e::pressure(),
        e::temperature().with_endpoint("ds"),
        e::temperature().with_endpoint("bme"),
    ],

    from_zigbee: [fz::temperature(), fz::humidity(), fz::soil_moisture(), fz::pressure(), fz::battery()],

    extend: [
        illuminance(),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("msRelativeHumidity", #{ endpoint: 1 }),
        zcl::bind("msPressureMeasurement", #{ endpoint: 1 }),
        zcl::bind("msSoilMoisture", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 2 }),
        reporting::battery_voltage(#{ endpoint: 1, min: 0, max: 3600, change: 0 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1, min: 0, max: 3600, change: 0 }),
        reporting::temperature(#{ endpoint: 1, min: 0, max: 3600, change: 0 }),
        reporting::humidity(#{ endpoint: 1, min: 0, max: 3600, change: 0 }),
        reporting::pressure_extended(#{ endpoint: 1, min: 0, max: 3600, change: 0 }),
        reporting::soil_moisture(#{ endpoint: 1, min: 0, max: 3600, change: 0 }),
        reporting::temperature(#{ endpoint: 2, min: 0, max: 3600, change: 0 }),
        zcl::read("msPressureMeasurement", ["scale"], #{ endpoint: 1 }),
    ],
});
