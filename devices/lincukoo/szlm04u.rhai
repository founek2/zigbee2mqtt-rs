// Lincukoo SZLM04U — Motion and brightness sensor
// Port of the zigbee-herdsman-converters definition (src/devices/lincukoo.ts, "SZLM04U").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_9ovska9w" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_bquwrqh1" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_9ovska9w" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_bquwrqh1" },
    ],
    model: "SZLM04U",
    vendor: "Lincukoo",
    description: "Motion and brightness sensor",

    exposes: [
        e::occupancy(),
        e::illuminance(),
        e::battery(),
        e::binary("usb_power", access::STATE, "ON", "OFF").with_description("check usb power plug in or not"),
        e::binary("switch", access::STATE, "ON", "OFF").with_description("enable or disable the sensor"),
        e::numeric("fading_time", access::STATE_SET).with_unit("s").with_description("Fading time").with_value_min(5).with_value_max(300).with_value_step(1),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "occupancy", "trueFalse0"],
            [101, "illuminance", "raw"],
            [4, "battery", "raw"],
            [102, "usb_power", "onOff"],
            [103, "switch", "onOff"],
            [104, "fading_time", "raw"],
        ]),
    ],
});
