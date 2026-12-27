// Tuya TS0207_water_leak_detector — Water leak detector
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts). It matches every
// TS0207 by its zigbee model (except the repeaters, which have fingerprints); the whitelabel
// Nous E4 (`_TZ3000_0s9gukzt`) is `crates/devices/definitions/nous/e4.rhai`.

device(#{
    zigbee_model: ["TS0207", "FNB54-WTS08ML1.0", "AY222Z", "HS222Z"],
    model: "TS0207_water_leak_detector",
    vendor: "Tuya",
    description: "Water leak detector",
    white_label: [
        #{ vendor: "CR Smart Home", model: "TS0207" },
        #{ vendor: "AOYAN", model: "AY222Z", description: "Water leak detector", fingerprint: [#{ model_id: "AY222Z", manufacturer_name: "AOYAN" }, #{ model_id: "AY222Z", manufacturer_name: "AOYAN  " }] },
        #{ vendor: "HYSYIOT", model: "HS222Z", description: "Water leak detector", fingerprint: [#{ model_id: "HS222Z", manufacturer_name: "HYSYIOT" }, #{ model_id: "TS0207", manufacturer_name: "HYSYIOT" }] },
        #{ vendor: "Meian", model: "SW02", description: "Water leak sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_kyb656no" }] },
        #{ vendor: "Aubess", model: "IH-K665", description: "Water leak sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_kstbkt6a" }] },
        #{ vendor: "HOBEIAN", model: "ZG-222ZA", description: "Water leak sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_k4ej3ww2" }, #{ manufacturer_name: "_TZ3000_abaplimj" }] },
        #{ vendor: "Tuya", model: "_TZ3000_mqiev3jk", description: "Solar powered rain sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_mqiev3jk" }] },
        #{ vendor: "Tuya", model: "TS0207_water_leak_detector_1", description: "Zigbee water flood sensor + 1m probe cable", fingerprint: [#{ manufacturer_name: "_TZ3000_ocjlo4ea" }, #{ manufacturer_name: "_TZ3000_upgcbody" }] },
        #{ vendor: "Tuya", model: "TS0207_water_leak_detector_3", description: "Zigbee water leak sensor", fingerprint: [#{ manufacturer_name: "_TYZB01_sqmd19i1" }] },
        #{ vendor: "Moes", model: "ZSS-QY-WL-C-MS", description: "Zigbee water leak sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_t6jriawg" }] },
        #{ vendor: "Tuya", model: "899WZ", description: "Water leak detector with 80DB Alarm", fingerprint: [#{ manufacturer_name: "_TZ3000_mugyhz0q" }] },
        #{ vendor: "Niceboy", model: "ORBIS Water Sensor", description: "Water leak sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_awvmkayh" }] },
        // Nous E4: its own script
        #{ vendor: "Mowe", model: "MW815R", description: "Rain sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_syetgitm" }] },
    ],
    from_zigbee: [fz::ias_water_leak_alarm_1(), fz::battery()],
    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1 }),
    ],
    device_exposes: [
        e::binary("water_leak", access::STATE, true, false).with_description("Indicates whether the device detected a water leak"),
        e::binary("battery_low", access::STATE, true, false).with_description("Indicates if the battery of this device is almost empty").with_category("diagnostic"),
        e::numeric("battery", access::STATE).with_unit("%").with_value_min(0).with_value_max(100).with_description("Remaining battery in %, can take up to 24 hours before reported").with_category("diagnostic"),
        // manufacturers without a tamper sensor
        e::unless_manufacturer(e::binary("tamper", access::STATE, true, false).with_description("Indicates whether the device is tampered"), ["_TZ3000_mugyhz0q", "_TZ3000_k4ej3ww2", "_TZ3000_kstbkt6a", "_TZ3000_upgcbody", "_TYZB01_ttvdudvx"]),
    ],
});
