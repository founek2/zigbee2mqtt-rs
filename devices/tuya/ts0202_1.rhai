// Tuya TS0202_1 — Motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0202_1").

device(#{
    fingerprint: [
        #{ model_id: "TS0202", manufacturer_name: "_TYZB01_jytabjkb" },
        #{ model_id: "TS0202", manufacturer_name: "_TZ3000_lltemgsf" },
        #{ model_id: "TS0202", manufacturer_name: "_TYZB01_5nr7ncpl" },
        #{ model_id: "TS0202", manufacturer_name: "_TZ3000_mg4dy6z6" },
        #{ model_id: "TS0202", manufacturer_name: "_TZ3000_bsvqrxru" },
    ],
    model: "TS0202_1",
    vendor: "Tuya",
    description: "Motion sensor",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::battery(),
        e::battery_voltage(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1_with_timeout(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
