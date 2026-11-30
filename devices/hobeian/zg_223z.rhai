// HOBEIAN ZG-223Z — Rainwater detection sensor
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-223Z").

device(#{
    zigbee_model: ["ZG-223Z", "HS118Z", "AY-223Z"],
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_jsaqgakf" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_u6x1zyv2" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_2pddnnrk" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_gt1gge3x" },
    ],
    model: "ZG-223Z",
    vendor: "HOBEIAN",
    description: "Rainwater detection sensor",
    white_label: [
        #{ vendor: "HYSYIOT", model: "HS118Z", description: "Rainwater detection sensor", fingerprint: [#{ model_id: "HS118Z", manufacturer_name: "HYSYIOT" }] },
        #{ vendor: "AOYAN", model: "AY-223Z", description: "Rainwater detection sensor", fingerprint: [#{ model_id: "AY-223Z", manufacturer_name: "AOYAN" }] },
    ],

    exposes: [
        e::enum_("rainwater", access::STATE, ["none", "raining"]).with_description("Sensor rainwater status"),
        e::illuminance(),
        e::numeric("sensitivity", access::STATE_SET).with_description("The larger the value, the more sensitive it is (refresh and update only while active)").with_value_min(0).with_value_max(9).with_value_step(1),
        e::numeric("illuminance_sampling", access::STATE_SET).with_unit("minutes").with_description("Brightness acquisition interval (refresh and update only while active)").with_value_min(1).with_value_max(480).with_value_step(1),
        e::battery(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "rainwater", #{ lookup: #{ "none": tuya::enum_(0), "raining": tuya::enum_(1) } }],
            [102, "illuminance", "raw"],
            [104, "battery", "raw"],
            [2, "sensitivity", "raw"],
            [101, "illuminance_sampling", "raw"],
        ]),
    ],
});
