// Custom devices (DiY) b-parasite — b-parasite open source soil moisture sensor
// Port of the zigbee-herdsman-converters definition (src/devices/custom_devices_diy.ts, "b-parasite").

device(#{
    zigbee_model: ["b-parasite"],
    model: "b-parasite",
    vendor: "Custom devices (DiY)",
    description: "b-parasite open source soil moisture sensor",

    exposes: [
        e::temperature(),
        e::humidity(),
        e::battery(),
        e::numeric("soil_moisture", access::STATE).with_unit("%").with_description("Measured soil moisture value"),
    ],

    from_zigbee: [fz::temperature(), fz::humidity(), fz::battery(), fz::soil_moisture()],

    extend: [
        illuminance(),
        identify(),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 10 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 10 }),
        zcl::bind("msRelativeHumidity", #{ endpoint: 10 }),
        zcl::bind("msSoilMoisture", #{ endpoint: 10 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 10 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 10 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 10 }),
        zcl::report("msRelativeHumidity", "measuredValue", 10, 3600, 100, #{ endpoint: 10 }),
        zcl::report("msSoilMoisture", "measuredValue", 10, 3600, 100, #{ endpoint: 10 }),
    ],
});
