// QA QARZ1DC — 1 channel switch
// Port of the zigbee-herdsman-converters definition (src/devices/qa.ts, "QARZ1DC").

device(#{
    fingerprint: [
        #{ model_id: "TS000F", manufacturer_name: "_TZ3210_a2erlvb8" },
    ],
    model: "QARZ1DC",
    vendor: "QA",
    description: "1 channel switch",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1]] }),
        tuya::base(),
        tuya::on_off(#{ endpoints: ["l1"] }),
    ],
});
