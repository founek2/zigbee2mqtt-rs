// Tuya _TZE204_w2vunxzm — Air pressure sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "_TZE204_w2vunxzm").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_w2vunxzm" },
    ],
    model: "_TZE204_w2vunxzm",
    vendor: "Tuya",
    description: "Air pressure sensor",

    exposes: [
        e::pressure(),
        e::temperature(),
        e::numeric("display_brightness", access::STATE_SET).with_description("Display brightness level (0 = off)").with_value_min(0).with_value_max(8).with_value_step(1),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [101, "pressure", "divideBy10"],
            [8, "temperature", "divideBy100"],
            [102, "display_brightness", "raw"],
        ]),
    ],
});
