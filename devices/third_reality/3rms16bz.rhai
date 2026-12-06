// Third Reality 3RMS16BZ — Wireless motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RMS16BZ").

device(#{
    zigbee_model: ["3RMS16BZ"],
    model: "3RMS16BZ",
    vendor: "Third Reality",
    description: "Wireless motion sensor",
    ota: true,

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::battery(),
        e::battery_voltage(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1(), fz::battery()],

    extend: [
        custom_cluster("3rMotionSpecialCluster", 65281, #{ "coolDownTime": #{ id: 1, type: 33, manufacturer_code: 4659 } }, #{ manufacturer_code: 4659 }),
    ],

    configure: [
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::set_power_source("Battery"),
    ],
});
