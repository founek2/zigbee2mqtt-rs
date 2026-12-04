// Tuya TS0202 — Motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts). It matches every
// TS0202 by its zigbee model; the whitelabel Nous E2 (`_TZ3000_h4wnrtck`) is `devices/nous/e2.rhai`.

device(#{
    zigbee_model: ["TS0202"],
    fingerprint: [#{ model_id: "WHD02", manufacturer_name: "_TZ3000_hktqahrq" }],
    model: "TS0202",
    vendor: "Tuya",
    description: "Motion sensor",
    white_label: [
        #{ vendor: "Mercator Ikuü", model: "SMA02P" },
        #{ vendor: "Tuya", model: "TY-ZPR06" },
        #{ vendor: "Tesla Smart", model: "TS0202" },
        #{ vendor: "MiBoxer", model: "PIR1-ZB", description: "PIR sensor", fingerprint: [#{ manufacturer_name: "_TZ3040_wqmtjsyk" }] },
        #{ vendor: "Tuya", model: "ZMS01", description: "Motion sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_otvn3lne" }] },
        // Nous E2: its own script
        #{ vendor: "Tuya", model: "809WZT", description: "Motion sensor", fingerprint: [#{ manufacturer_name: "_TZ3040_bb6xaihh" }] },
        #{ vendor: "Niceboy", model: "ORBIS Motion Sensor", description: "Motion sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_qomxlryd" }] },
        #{ vendor: "Luminea", model: "ZX-5311", description: "Motion sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_jmrgyl7o" }] },
        #{ vendor: "Tuya", model: "ZP01", description: "Motion sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_lf56vpxj" }, #{ manufacturer_name: "_TZ3040_o4mkahkc" }] },
        #{ vendor: "Tuya", model: "HW500A", description: "Motion sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_bsvqrxru" }] },
        #{ vendor: "Nedis", model: "ZBSM10WT", description: "Motion sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_nss8amz9" }] },
    ],
    from_zigbee: [fz::ias_occupancy_alarm_1(), fz::battery(), fz::ias_occupancy_alarm_1_report()],
    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        // fails for some (Koenkk/zigbee2mqtt#13708)
        zcl::attempt([
            zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
            zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
            zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
            zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        ]),
    ],
    device_exposes: [
        e::binary("occupancy", access::STATE, true, false).with_description("Indicates whether the device detected occupancy"),
        e::binary("battery_low", access::STATE, true, false).with_description("Indicates if the battery of this device is almost empty").with_category("diagnostic"),
        e::numeric("battery", access::STATE).with_unit("%").with_value_min(0).with_value_max(100).with_description("Remaining battery in %, can take up to 24 hours before reported").with_category("diagnostic"),
        e::numeric("voltage", access::STATE).with_unit("mV").with_description("Voltage of the battery in millivolts").with_category("diagnostic"),
        e::unless_manufacturer(e::binary("tamper", access::STATE, true, false).with_description("Indicates whether the device is tampered"), ["_TZ3000_bsvqrxru", "_TZ3000_nss8amz9"]),
    ],
});
