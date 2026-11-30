// Tuya SM0202 — Motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "SM0202").

device(#{
    zigbee_model: ["SM0202"],
    model: "SM0202",
    vendor: "Tuya",
    description: "Motion sensor",
    white_label: [
        #{ vendor: "Cleverio", model: "SS200", description: "Motion sensor", fingerprint: [#{ manufacturer_name: "_TYZB01_z2umiwvq" }] },
        #{ vendor: "Marmitek", model: "SM0202_1", description: "Motion sensor", fingerprint: [#{ manufacturer_name: "_TYZB01_yr95mpib" }] },
    ],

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
