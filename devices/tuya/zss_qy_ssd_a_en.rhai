// Tuya ZSS-QY-SSD-A-EN — Smart smoke alarm
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZSS-QY-SSD-A-EN").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_e2bedvo9" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_dnz6yvl2" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_e2bedvo9" },
    ],
    model: "ZSS-QY-SSD-A-EN",
    vendor: "Tuya",
    description: "Smart smoke alarm",

    exposes: [
        e::smoke(),
        e::binary("fault_alarm", access::STATE, true, false).with_description("Indicates whether a fault was detected"),
        e::enum_("battery_state", access::STATE, ["low", "medium", "high"]).with_description("State of the battery").with_category("diagnostic"),
        e::battery(),
        e::binary("silence", access::STATE_SET, true, false).with_description("Silence the alarm"),
        e::binary("self_test", access::STATE_SET, true, false).with_description("Indicates whether the device is being self-tested"),
        e::numeric("smoke_concentration", access::STATE).with_unit("ppm").with_description("Parts per million of smoke detected"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "smoke", "trueFalse0"],
            [2, "smoke_concentration", "divideBy10"],
            [11, "fault_alarm", "trueFalse1"],
            [14, "battery_state", "batteryState"],
            [15, "battery", "raw"],
            [16, "silence", "raw"],
            [17, "self_test", "raw"],
        ]),
    ],
});
