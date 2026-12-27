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
        reporting::battery_percentage_remaining(#{ endpoint: 10 }),
        reporting::temperature(#{ endpoint: 10 }),
        reporting::humidity(#{ endpoint: 10 }),
        reporting::soil_moisture(#{ endpoint: 10 }),
    ],
});
