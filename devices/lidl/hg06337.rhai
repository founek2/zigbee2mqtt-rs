// Lidl HG06337 — Silvercrest smart plug (EU, CH, FR, BS, DK)
// Port of the zigbee-herdsman-converters definition (src/devices/lidl.ts, "HG06337").

device(#{
    fingerprint: [
        #{ manufacturer_name: "_TZ3000_kdi2o9m6" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_plyvnuf5" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_wamqdr3f" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_00mk2xzy" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_upjrsxh1" },
        #{ manufacturer_name: "_TZ3000_00mk2xzy" },
    ],
    model: "HG06337",
    vendor: "Lidl",
    description: "Silvercrest smart plug (EU, CH, FR, BS, DK)",

    extend: [
        tuya::base(),
        tuya::on_off(#{ indicator_mode: true }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 11 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 11 }),
    ],
});
