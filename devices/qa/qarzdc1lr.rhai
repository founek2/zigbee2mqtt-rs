// QA QARZDC1LR — 1 channel long range switch
// Port of the zigbee-herdsman-converters definition (src/devices/qa.ts, "QARZDC1LR").

device(#{
    fingerprint: [
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_gtdswg8k" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_qh6qjuan" },
    ],
    model: "QARZDC1LR",
    vendor: "QA",
    description: "1 channel long range switch",

    extend: [
        tuya::base(),
        device_endpoints(#{ endpoints: [["l1", 1]] }),
        tuya::on_off(#{ endpoints: ["l1"], switch_type: true }),
    ],
});
