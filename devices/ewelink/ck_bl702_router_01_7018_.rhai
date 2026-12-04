// eWeLink CK-BL702-ROUTER-01(7018) — USB router
// Port of the zigbee-herdsman-converters definition (src/devices/ewelink.ts, "CK-BL702-ROUTER-01(7018)").

device(#{
    zigbee_model: ["CK-BL702-ROUTER-01(7018)"],
    fingerprint: [
        #{ model_id: "TS0207", manufacturer_name: "_TZ3000_hgm6k8ku" },
        #{ model_id: "TS0207", manufacturer_name: "_TZ3000_piuensvr" },
        #{ model_id: "TS0207", manufacturer_name: "_TZ3000_mmzmkkd4" },
    ],
    model: "CK-BL702-ROUTER-01(7018)",
    vendor: "eWeLink",
    description: "USB router",
    white_label: [
        #{ vendor: "HOBEIAN", model: "ZG-807Z", description: "USB signal repeater", fingerprint: [#{ manufacturer_name: "_TZ3000_piuensvr" }, #{ manufacturer_name: "_TZ3000_hgm6k8ku" }, #{ manufacturer_name: "HOBEIAN" }] },
        #{ vendor: "COOLO", model: "ZG-807ZL", description: "USB signal repeater", fingerprint: [#{ manufacturer_name: "_TZ3000_mmzmkkd4" }, #{ manufacturer_name: "COOLO" }] },
    ],

    from_zigbee: [fz::linkquality_from_basic()],
});
