// iHseno TS0601_human_presence — Human presence sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_human_presence").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_debczeci" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_1lvln0x6" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_debczeci" },
    ],
    model: "TS0601_human_presence",
    vendor: "iHseno",
    description: "Human presence sensor",

    exposes: [
        e::binary("presence", access::STATE, true, false).with_description("Human presence detected"),
        e::battery().with_description("Battery percentage"),
        e::enum_("sensitivity", access::STATE_SET, ["low", "middle", "high"]).with_description("Sensor sensitivity"),
        e::enum_("delay_time", access::STATE_SET, ["15s", "30s", "60s"]).with_description("Delay time in seconds"),
    ],

    extend: [
        tuya::base(#{ force_time_updates: true }),
        tuya::datapoints([
            [1, "presence", "trueFalse0"],
            [4, "battery", "raw"],
            [9, "sensitivity", #{ lookup: #{ "low": 0, "middle": 1, "high": 2 } }],
            [10, "delay_time", #{ lookup: #{ "15s": 0, "30s": 1, "60s": 2 } }],
        ]),
    ],
});
