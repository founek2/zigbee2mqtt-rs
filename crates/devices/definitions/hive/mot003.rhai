// Hive MOT003 — Motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/hive.ts, "MOT003").

device(#{
    zigbee_model: ["MOT003"],
    model: "MOT003",
    vendor: "Hive",
    description: "Motion sensor",

    exposes: [
        e::temperature(),
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::temperature(), fz::ias_occupancy_alarm_1_with_timeout(), fz::battery()],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 6 }),
        zcl::bind("genPowerCfg", #{ endpoint: 6 }),
        reporting::temperature(#{ endpoint: 6 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 6 }),
        reporting::battery_percentage_remaining(#{ endpoint: 6 }),
    ],
});
