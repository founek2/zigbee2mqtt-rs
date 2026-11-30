// Linkind ZS1100400-IN-V1A02 — PIR motion sensor, wireless motion detector
// Port of the zigbee-herdsman-converters definition (src/devices/linkind.ts, "ZS1100400-IN-V1A02").

device(#{
    zigbee_model: ["ZB-MotionSensor-D0003"],
    model: "ZS1100400-IN-V1A02",
    vendor: "Linkind",
    description: "PIR motion sensor, wireless motion detector",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
