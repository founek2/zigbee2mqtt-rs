// QA QARZ4LR — 4 channel long range switch
// Port of the zigbee-herdsman-converters definition (src/devices/qa.ts, "QARZ4LR").

device(#{
    fingerprint: [
        #{ model_id: "TS0004", manufacturer_name: "_TZ3000_wwtnshol" },
    ],
    model: "QARZ4LR",
    vendor: "QA",
    description: "4 channel long range switch",
    multi_endpoint: true,

    extend: [
        tuya::base(),
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3], ["l4", 4]] }),
        tuya::on_off(#{ endpoints: ["l1", "l2", "l3", "l4"], switch_type: true }),
    ],
});
