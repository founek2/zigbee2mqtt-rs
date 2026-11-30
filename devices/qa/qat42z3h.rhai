// QA QAT42Z3H — 3 channel wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/qa.ts, "QAT42Z3H").

device(#{
    fingerprint: [
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_pmsxmttq" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_0q5fjqgw" },
    ],
    model: "QAT42Z3H",
    vendor: "QA",
    description: "3 channel wall switch",
    multi_endpoint: true,

    extend: [
        tuya::base(),
        device_endpoints(#{ endpoints: [["left", 1], ["center", 2], ["right", 3]] }),
        tuya::on_off(#{ endpoints: ["left", "center", "right"], backlight_mode_off_on: true }),
    ],
});
