// QA QAT42Z2H — 2 channel wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/qa.ts, "QAT42Z2H").

device(#{
    fingerprint: [
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_gkesadus" },
    ],
    model: "QAT42Z2H",
    vendor: "QA",
    description: "2 channel wall switch",
    multi_endpoint: true,

    extend: [
        tuya::base(),
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        tuya::on_off(#{ endpoints: ["l1", "l2"], backlight_mode_off_on: true }),
    ],
});
