// QA QARZ3LR — 3 channel long range switch
// Port of the zigbee-herdsman-converters definition (src/devices/qa.ts, "QARZ3LR").

device(#{
    fingerprint: [
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_zeuulson" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ33000_d9yfgzur" },
    ],
    model: "QARZ3LR",
    vendor: "QA",
    description: "3 channel long range switch",
    multi_endpoint: true,

    extend: [
        tuya::base(),
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3]] }),
        tuya::on_off(#{ endpoints: ["l1", "l2", "l3"], switch_type: true }),
    ],
});
