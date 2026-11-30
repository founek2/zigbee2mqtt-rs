// Climax RS-23ZBS — Temperature & humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/climax.ts, "RS-23ZBS").

device(#{
    zigbee_model: ["RS_00.00.02.06TC"],
    model: "RS-23ZBS",
    vendor: "Climax",
    description: "Temperature & humidity sensor",

    exposes: [
        e::temperature(),
        e::humidity(),
    ],

    from_zigbee: [fz::temperature(), fz::humidity()],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("msRelativeHumidity", #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
    ],
});
