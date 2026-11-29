// Tuya TS011F_plug_2 — Smart plug (without power monitoring)
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS011F_plug_2").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_hyfvrar3" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_v1pdxuqq" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_8a833yls" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_bfn1w0mm" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_nzkqcvvs" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_rtcrrvia" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_ysiog9xi" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_o1jzcxou" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3210_nhqka112" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_uyrhiafs" },
    ],
    model: "TS011F_plug_2",
    vendor: "Tuya",
    description: "Smart plug (without power monitoring)",
    white_label: [
        #{ vendor: "BSEED", model: "_TZ3000_o1jzcxou", description: "Wall-mounted electrical EU/FR/UK socket", fingerprint: [#{ manufacturer_name: "_TZ3000_o1jzcxou" }] },
        #{ vendor: "BSEED", model: "S-PC86ZEUSK1B", description: "Wall-mounted electrical EU socket", fingerprint: [#{ manufacturer_name: "_TZ3000_uyrhiafs" }] },
    ],

    extend: [
        tuya::base(),
        tuya::on_off(#{ power_outage_memory: true, indicator_mode: true, child_lock: true, on_off_countdown: true }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
    ],
});
