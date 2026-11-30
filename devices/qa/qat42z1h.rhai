// QA QAT42Z1H — 1 channel wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/qa.ts, "QAT42Z1H").

device(#{
    fingerprint: [
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_dov0a3p1" },
    ],
    model: "QAT42Z1H",
    vendor: "QA",
    description: "1 channel wall switch",

    extend: [
        tuya::base(),
        device_endpoints(#{ endpoints: [["l1", 1]] }),
        tuya::on_off(#{ endpoints: ["l1"], backlight_mode_off_on: true }),
    ],
});
