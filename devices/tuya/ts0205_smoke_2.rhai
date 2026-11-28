// Tuya TS0205_smoke_2 — Optical smoke sensor (model YG500A on the PCB)
// Port of the zigbee-herdsman-converters definition "TS0205" (src/devices/tuya.ts); TS0205_smoke_2
// is its whitelabel identified by the manufacturer name
// `tuya.whitelabel("Tuya", "TS0205_smoke_2", ..., ["_TZ3210_up3pngle"])`.
//
// Pairing: hold the reset button on the side ~5 s until the green LED blinks.

device(#{
    fingerprint: [#{ model_id: "TS0205", manufacturer_name: "_TZ3210_up3pngle" }],
    model: "TS0205_smoke_2",
    vendor: "Tuya",
    description: "Optical smoke sensor (model YG500A on the PCB)",

    // Configuring battery % reporting fails on most TS0205 (Koenkk/zigbee2mqtt#22421) ...
    extend: [
        battery(#{ percentage_reporting: false }),
        ias_zone_alarm(#{ zone_type: "smoke", zone_attributes: ["alarm_1", "tamper"] }),
    ],

    // ... but this version requires it (Koenkk/zigbee-herdsman-converters#8004):
    // reporting.bind(genPowerCfg) + reporting.batteryPercentageRemaining()
    configure: [
        zcl::bind("genPowerCfg"),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"]),
    ],
});
