// Tuya TS0207_repeater — Repeater
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0207_repeater").

device(#{
    fingerprint: [
        #{ model_id: "TS0207", manufacturer_name: "_TZ3000_m0vaazab" },
        #{ model_id: "TS0207", manufacturer_name: "_TZ3000_ufttklsz" },
        #{ model_id: "TS0207", manufacturer_name: "_TZ3000_nkkl7uzv" },
        #{ model_id: "TS0207", manufacturer_name: "_TZ3000_misw04hq" },
        #{ model_id: "TS0207", manufacturer_name: "_TZ3000_nlsszmzl" },
        #{ model_id: "TS0207", manufacturer_name: "_TZ3000_gszjt2xx" },
        #{ model_id: "TS0207", manufacturer_name: "_TZ3000_wlquqiiz" },
        #{ model_id: "TS0207", manufacturer_name: "_TZ3000_5k5vh43t" },
        #{ model_id: "TS0207", manufacturer_name: "_TZ3000_kxlmv9ag" },
        #{ model_id: "TS0207", manufacturer_name: "_TZ3000_wmlc9p9z" },
        #{ model_id: "TS0207", manufacturer_name: "_TZ3000_shopg9ss" },
        #{ model_id: "TS0207", manufacturer_name: "_TZ3000_n0lphcok" },
        #{ model_id: "TS0207", manufacturer_name: "_TZ3000_r80pzsb9" },
        #{ model_id: "TS0207", manufacturer_name: "_TZ3000_sgpbz53b" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_n0lphcok" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_wn65ixz9" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_trdx8uxs" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_gdsvhfao" },
    ],
    model: "TS0207_repeater",
    vendor: "Tuya",
    description: "Repeater",
    white_label: [
        #{ vendor: "Tuya", model: "TS0001_repeater", description: "Zigbee signal repeater", fingerprint: [#{ manufacturer_name: "_TZ3000_n0lphcok" }, #{ manufacturer_name: "_TZ3000_wn65ixz9" }, #{ manufacturer_name: "_TZ3000_trdx8uxs" }, #{ manufacturer_name: "_TZ3000_gdsvhfao" }] },
    ],

    from_zigbee: [fz::linkquality_from_basic()],
});
