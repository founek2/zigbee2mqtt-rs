// Mercator Ikuü SMA02P — Motion detector
// Port of the zigbee-herdsman-converters definition (src/devices/mercator.ts, "SMA02P").

device(#{
    fingerprint: [
        #{ model_id: "TS0202", manufacturer_name: "_TYZB01_qjqgmqxr" },
    ],
    model: "SMA02P",
    vendor: "Mercator Ikuü",
    description: "Motion detector",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
        e::battery_voltage(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1(), fz::battery(), fz::ias_occupancy_alarm_1_report()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::attempt([
            zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
            zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        ]),
    ],
});
