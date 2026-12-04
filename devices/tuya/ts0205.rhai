// Tuya TS0205 — Smoke sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts). It matches every
// TS0205 by its zigbee model; the whitelabel TS0205_smoke_2 (`_TZ3210_up3pngle`), which also gets
// herdsman's manufacturer specific battery reporting in configure, is `ts0205_smoke_2.rhai`.

device(#{
    zigbee_model: ["TS0205"],
    model: "TS0205",
    vendor: "Tuya",
    description: "Smoke sensor",
    white_label: [
        #{ vendor: "Tesla Smart", model: "TSL-SEN-SMOKE" },
        #{ vendor: "Dongguan Daying Electornics Technology", model: "YG400A" },
        #{
            vendor: "Nedis",
            model: "ZBDS10WT",
            description: "Smoke sensor",
            fingerprint: [#{ model_id: "TS0205", manufacturer_name: "_TYZB01_wqcac7lo" }],
        },
    ],

    // Configuring battery % reporting fails (Koenkk/zigbee2mqtt#22421)
    extend: [
        battery(#{ percentage_reporting: false }),
        ias_zone_alarm(#{ zone_type: "smoke", zone_attributes: ["alarm_1", "tamper"] }),
    ],
});
