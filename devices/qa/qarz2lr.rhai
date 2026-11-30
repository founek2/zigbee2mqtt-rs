// QA QARZ2LR — 2 channel long range switch
// Port of the zigbee-herdsman-converters definition (src/devices/qa.ts, "QARZ2LR").

device(#{
    fingerprint: [
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_rfjctviq" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3210_pdnwpnz5" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3210_a2erlvb8" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_yxmafzmd" },
    ],
    model: "QARZ2LR",
    vendor: "QA",
    description: "2 channel long range switch",
    multi_endpoint: true,

    extend: [
        tuya::base(),
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        tuya::on_off(#{ endpoints: ["l1", "l2"], switch_type: true }),
    ],
});
