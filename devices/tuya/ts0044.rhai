// Tuya TS0044 — Wireless switch with 4 buttons
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0044").

device(#{
    zigbee_model: ["TS0044"],
    model: "TS0044",
    vendor: "Tuya",
    description: "Wireless switch with 4 buttons",
    white_label: [
        #{ vendor: "Lonsonho", model: "TS0044" },
        #{ vendor: "Haozee", model: "ESW-OZAA-EU" },
        #{ vendor: "Moes", model: "ZT-SY-EU-G-4S-WH-MS" },
        #{ vendor: "Nedis", model: "ZBWS40WT" },
        #{ vendor: "Nous", model: "C1" },
        #{ vendor: "Moes", model: "ZT-SR-EU4", description: "Star Ring 4 Gang Scene Switch", fingerprint: [#{ manufacturer_name: "_TZ3000_a4xycprs" }] },
        #{ vendor: "Tuya", model: "TS0044_1", description: "Zigbee 4 button remote - 12 scene", fingerprint: [#{ manufacturer_name: "_TZ3000_dziaict4" }, #{ manufacturer_name: "_TZ3000_j61x9rxn" }] },
        #{ vendor: "iHseno", model: "_TZ3000_mh9px7cq", description: "Zigbee 4 button remote - 12 scene", fingerprint: [#{ manufacturer_name: "_TZ3000_mh9px7cq" }] },
        #{ vendor: "iHseno", model: "TS0044_5tqxpine", description: "Zigbee 4 button wall switch", fingerprint: [#{ manufacturer_name: "_TZ3000_5tqxpine" }] },
        #{ vendor: "Tuya", model: "TM-YKQ004", description: "Zigbee 4 button remote - 12 scene", fingerprint: [#{ manufacturer_name: "_TZ3000_u3nv1jwk" }] },
        #{ vendor: "HOBEIAN", model: "ZG-101ZS", description: "Star Ring 4 Gang Scene Switch", fingerprint: [#{ manufacturer_name: "_TZ3000_bgtzm4ny" }] },
        #{ vendor: "Moes", model: "XH-SY-04Z", description: "4 button portable remote control", fingerprint: [#{ manufacturer_name: "_TZ3000_kfu8zapd" }] },
        #{ vendor: "LoraTap", model: "SS6400ZB", description: "4 button portable remote control", fingerprint: [#{ manufacturer_name: "_TZ3000_ee8nrt2l" }] },
        #{ vendor: "Zemismart", model: "ZMR4_1", description: "4 button portable remote control (without dimmer)", fingerprint: [#{ manufacturer_name: "_TZ3000_xwuveizv" }] },
        #{ vendor: "Tuya", model: "TS0044_2", description: "Wireless switch with 4 buttons", fingerprint: [#{ manufacturer_name: "_TZ3000_zgyzgdua" }] },
        #{ vendor: "Mowe", model: "MW794Z", description: "Mausklick series 4 gang scene switch", fingerprint: [#{ manufacturer_name: "_TZ3000_1hypixdr" }] },
    ],

    exposes: [
        e::action(["1_single", "1_double", "1_hold", "2_single", "2_double", "2_hold", "3_single", "3_double", "3_hold", "4_single", "4_double", "4_hold"]),
    ],

    from_zigbee: [tuya::fz_on_off_action()],

    extend: [
        tuya::base(),
        battery(#{ voltage: true, percentage_reporting: false }),
    ],
});
