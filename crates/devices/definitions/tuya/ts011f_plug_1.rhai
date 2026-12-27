// Tuya TS011F_plug_1 — Smart plug (with power monitoring)
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts). It matches every TS011F
// by its zigbee model; the plugs identified by a fingerprint (TS011F_plug_2 / _3, other TS011F
// scripts) take precedence. The whitelabels Nous A1Z, A6Z, A7Z, A9Z and A10Z are their own scripts.

const EIGHTREE = ["_TZ3008_tary5dvv", "_TZ3210_iooniers", "_TZ3008_iooniers", "_TZ3008_xvfd3nkp", "_TZ3008_qziabvzj"];

device(#{
    zigbee_model: ["TS011F"],
    // These report an applicationVersion caught by the version-only fingerprints of TS011F_plug_3
    // (metering by polling), but they do support attribute reporting: EIGHTREE (a literal list,
    // read without running the script)
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3008_tary5dvv" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3210_iooniers" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3008_iooniers" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3008_xvfd3nkp" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3008_qziabvzj" },
    ],
    model: "TS011F_plug_1",
    vendor: "Tuya",
    description: "Smart plug (with power monitoring)",
    white_label: [
        #{ vendor: "LELLKI", model: "TS011F_plug" },
        #{ vendor: "BlitzWolf", model: "BW-SHP15" },
        #{ vendor: "BlitzWolf", model: "BW-SHP13" },
        #{ vendor: "MatSee Plus", model: "PJ-ZSW01" },
        #{ vendor: "MODEMIX", model: "MOD037" },
        #{ vendor: "MODEMIX", model: "MOD048" },
        #{ vendor: "Coswall", model: "CS-AJ-DE2U-ZG-11" },
        #{ vendor: "Aubess", model: "TS011F_plug_1" },
        #{ vendor: "NEO Coolcam", model: "PLUG-001SPB2" },
        #{ vendor: "Haozee", model: "HT-SP-ZB-01" },
        #{ vendor: "BSEED", model: "TS011F_plug_1_2", description: "Wall-mounted electrical EU/FR/UK socket with power monitoring", fingerprint: [#{ manufacturer_name: "_TZ3000_4ux0ondb" }, #{ manufacturer_name: "_TZ3000_b28wrpvx" }, #{ manufacturer_name: "_TZ3210_4ux0ondb" }, #{ manufacturer_name: "_TZ3000_2uollq9d" }, #{ manufacturer_name: "_TZ3210_2uollq9d" }, #{ manufacturer_name: "_TZ3210_zifx0xoj" }, #{ manufacturer_name: "_TZ3000_ko6v90pg" }] },
        #{ vendor: "BSEED", model: "_TZ3210_5ct6e7ye", description: "Wall-mounted electrical EU/FR/UK socket with power monitoring and USB", fingerprint: [#{ manufacturer_name: "_TZ3210_5ct6e7ye" }] },
        // Nous A1Z: its own script
        #{ vendor: "Moes", model: "Moes_plug", description: "Smart plug (with power monitoring)", fingerprint: [#{ manufacturer_name: "_TZ3000_yujkchbz" }] },
        #{ vendor: "Moes", model: "ZK-EU", description: "Smart wallsocket (with power monitoring)", fingerprint: [#{ manufacturer_name: "_TZ3000_ss98ec5d" }] },
        #{ vendor: "Elivco", model: "LSPA9", description: "Smart plug (with power monitoring)", fingerprint: [#{ manufacturer_name: "_TZ3000_okaz9tjs" }] },
        #{ vendor: "PSMART", model: "T440", description: "Smart wallsocket (with power monitoring)", fingerprint: [#{ manufacturer_name: "_TZ3000_y4ona9me" }] },
        // Nous A6Z: its own script
        #{ vendor: "Nedis", model: "ZBPO130FWT", description: "Outdoor smart plug (with power monitoring)", fingerprint: [#{ manufacturer_name: "_TZ3000_3ias4w4o" }] },
        // Nous A9Z: its own script
        #{ vendor: "Girier", model: "JR-ZPM01", description: "Smart Plug", fingerprint: [#{ manufacturer_name: "_TZ3000_ww6drja5" }] },
        #{ vendor: "Zbeacon", model: "TS011F_plug_1_1", description: "Smart plug (with power monitoring)", fingerprint: [#{ manufacturer_name: "Zbeacon" }] },
        #{ vendor: "AOYAN", model: "TS011F_AOYAN", description: "Smart plug with power monitoring", fingerprint: [#{ manufacturer_name: "AOYAN  " }] },
        #{ vendor: "NEO", model: "NAS-WR01B", description: "Smart plug (with electrical measurements)", fingerprint: [#{ manufacturer_name: "_TZ3000_gjnozsaz" }] },
        #{ vendor: "GreenSun", model: "HSC-ZW-EU", description: "Outdoor Smart Plug (with power monitoring)", fingerprint: [#{ manufacturer_name: "_TZ3000_cicwjqth" }] },
        #{ vendor: "MatSee Plus", model: "PJ-MINI-ZSW01", description: "Smart Socket Switch Module (with power monitoring)", fingerprint: [#{ manufacturer_name: "_TZ3000_cjrngdr3" }, #{ manufacturer_name: "_TZ3210_cjrngdr3" }] },
        #{ vendor: "BlitzWolf", model: "BW-SHP13", description: "Smart plug (with power monitoring)", fingerprint: [#{ manufacturer_name: "_TZ3000_amdymr7l" }] },
        #{ vendor: "NEO Coolcam", model: "PLUG-001SPB2", description: "Smart plug (with power monitoring)", fingerprint: [#{ manufacturer_name: "_TZ3000_zloso4jk" }] },
        #{ vendor: "Haozee", model: "HT-SP-ZB-01", description: "Smart plug (with power monitoring)", fingerprint: [#{ manufacturer_name: "_TZ3210_w0qqde0g" }] },
        #{ vendor: "EIGHTREE", model: "EIGHTREE Socket", description: "Smart plug (with power monitoring)", fingerprint: [#{ manufacturer_name: "_TZ3008_tary5dvv" }, #{ manufacturer_name: "_TZ3210_iooniers" }, #{ manufacturer_name: "_TZ3008_iooniers" }, #{ manufacturer_name: "_TZ3008_xvfd3nkp" }, #{ manufacturer_name: "_TZ3008_qziabvzj" }] },
        #{ vendor: "EMOS", model: "IP-3010S", description: "Outdoor smart plug (with power monitoring)", fingerprint: [#{ manufacturer_name: "_TZ3000_npg02xft" }] },
        // Nous A7Z, A10Z: their own scripts
    ],
    ota: true,
    extend: [
        tuya::base(),
        tuya::on_off(#{
            electrical_measurements: "ts011f",
            power_outage_memory: #{ unless_manufacturer: ["_TZ3000_cicwjqth"] },
            indicator_mode: #{ unless_manufacturer: ["_TZ3000_ww6drja5"] },
            child_lock: #{ unless_manufacturer: ["_TZ3000_cicwjqth"] },
            on_off_countdown: #{ unless_manufacturer: ["_TZ3000_cicwjqth"] },
            switch_type_button: #{ unless_manufacturer: ["_TZ3000_w0qqde0g", "_TZ3000_typdpbpg", "_TZ3008_reatplte"] },
        }),
        identify(),
    ],
    configure: [
        // tuya.configureMagicPacket
        tuya::configure_magic_packet(),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        // Koenkk/zigbee2mqtt#29034
        zcl::if_device(#{ manufacturer_name: ["_TZ3000_okaz9tjs"] }, [], [
            zcl::report("seMetering", "currentSummDelivered", 5, 3600, 257, #{ endpoint: 1 }),
            zcl::report("haElectricalMeasurement", "rmsVoltage", 5, 3600, 5, #{ endpoint: 1 }),
            zcl::report("haElectricalMeasurement", "rmsCurrent", 5, 3600, 50, #{ endpoint: 1 }),
        ]),
        // INVALID_DATA_TYPE for these (Koenkk/zigbee2mqtt#20028)
        zcl::if_device(#{ manufacturer_name: ["_TZ3000_0zfrhq4i", "_TZ3000_okaz9tjs", "_TZ3000_typdpbpg", "_TZ3000_ww6drja5", "Zbeacon", "_TZ3000_cicwjqth"] }, [], [
            zcl::report("haElectricalMeasurement", "activePower", 5, 3600, 10, #{ endpoint: 1 }),
        ]),
        zcl::if_device(#{ manufacturer_name: ["_TZ3000_typdpbpg"] },
            [zcl::save_attributes("haElectricalMeasurement", #{ acCurrentDivisor: 2000, acCurrentMultiplier: 1 }, #{ endpoint: 1 })],
            [zcl::save_attributes("haElectricalMeasurement", #{ acCurrentDivisor: 1000, acCurrentMultiplier: 1 }, #{ endpoint: 1 })]),
        // the multipliers / divisors the device has override the defaults (not all have them)
        zcl::optional(zcl::read("haElectricalMeasurement", ["acVoltageMultiplier"], #{ endpoint: 1 })),
        zcl::optional(zcl::read("haElectricalMeasurement", ["acVoltageDivisor"], #{ endpoint: 1 })),
        zcl::optional(zcl::read("haElectricalMeasurement", ["acPowerMultiplier"], #{ endpoint: 1 })),
        zcl::optional(zcl::read("haElectricalMeasurement", ["acPowerDivisor"], #{ endpoint: 1 })),
        // these report their current scale correctly; other plugs report a wrong divisor
        zcl::if_device(#{ manufacturer_name: EIGHTREE }, [
            zcl::optional(zcl::read("haElectricalMeasurement", ["acCurrentMultiplier"], #{ endpoint: 1 })),
            zcl::optional(zcl::read("haElectricalMeasurement", ["acCurrentDivisor"], #{ endpoint: 1 })),
        ], []),
        zcl::save_attributes("seMetering", #{ divisor: 100, multiplier: 1 }, #{ endpoint: 1 }),
        zcl::attach_output_cluster("genOta", #{ endpoint: 1 }),
    ],
});
