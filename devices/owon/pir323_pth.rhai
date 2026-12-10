// OWON PIR323-PTH — Multi-sensor
// Port of the zigbee-herdsman-converters definition (src/devices/owon.ts, "PIR323-PTH").

device(#{
    zigbee_model: ["PIR323-PTH", "PIR323-PTH-20"],
    model: "PIR323-PTH",
    vendor: "OWON",
    description: "Multi-sensor",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::temperature(),
        e::humidity(),
    ],

    from_zigbee: [fz::battery(), fz::ias_occupancy_alarm_1(), fz::temperature(), fz::humidity(), fz::occupancy_timeout()],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 2 }),
        zcl::bind("msRelativeHumidity", #{ endpoint: 2 }),
        zcl::set_power_source("Battery"),
    ],
});
