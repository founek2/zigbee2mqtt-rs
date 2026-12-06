// Immax 07047L — Intelligent motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/immax.ts, "07047L").

device(#{
    zigbee_model: ["4in1-Sensor-ZB3.0"],
    model: "07047L",
    vendor: "Immax",
    description: "Intelligent motion sensor",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
        e::temperature(),
        e::humidity(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1(), fz::battery(), fz::temperature(), fz::humidity()],

    extend: [
        illuminance(),
    ],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("msRelativeHumidity", #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::report("msRelativeHumidity", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
    ],
});
