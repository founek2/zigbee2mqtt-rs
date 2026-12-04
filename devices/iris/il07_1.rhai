// Iris iL07_1 — Motion Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/iris.ts, "iL07_1").

device(#{
    zigbee_model: ["1117-S"],
    model: "iL07_1",
    vendor: "Iris",
    description: "Motion Sensor",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::temperature(),
        e::humidity(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_2(), fz::temperature(), fz::humidity()],

    extend: [
        battery(#{ voltage: true, voltage_reporting: true, voltage_to_percentage: "3V_2100" }),
    ],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("msRelativeHumidity", #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::report("msRelativeHumidity", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
    ],
});
