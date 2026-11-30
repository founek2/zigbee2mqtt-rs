// Tuya TS0202_2 — Motion sensor with scene switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0202_2").

device(#{
    fingerprint: [
        #{ model_id: "TS0202", manufacturer_name: "_TZ3210_cwamkvua" },
    ],
    model: "TS0202_2",
    vendor: "Tuya",
    description: "Motion sensor with scene switch",
    white_label: [
        #{ vendor: "Linkoze", model: "LKMSZ001" },
    ],

    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::occupancy(),
        e::action(["single", "double", "hold"]),
        e::enum_("light", access::STATE, ["dark", "bright"]),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1(), fz::battery()],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [102, "light", #{ lookup: #{ "dark": false, "bright": true } }],
            [101, "action", #{ lookup: #{ "single": 0, "double": 1, "hold": 2 } }],
        ]),
    ],

    configure: [
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
    ],
});
