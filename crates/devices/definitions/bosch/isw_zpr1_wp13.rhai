// Bosch ISW-ZPR1-WP13 — Motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/bosch.ts, "ISW-ZPR1-WP13").

device(#{
    zigbee_model: ["ISW-ZPR1-WP13"],
    model: "ISW-ZPR1-WP13",
    vendor: "Bosch",
    description: "Motion sensor",

    exposes: [
        e::temperature(),
        e::battery(),
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::temperature(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } }), fz::ias_occupancy_alarm_1()],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 5 }),
        zcl::bind("genPowerCfg", #{ endpoint: 5 }),
        reporting::temperature(#{ endpoint: 5 }),
        reporting::battery_voltage(#{ endpoint: 5 }),
    ],
});
