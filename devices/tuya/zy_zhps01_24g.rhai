// Tuya ZY-ZHPS01-24G — 24GHz mmWave human presence sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZY-ZHPS01-24G").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_bvfld3xc" },
    ],
    model: "ZY-ZHPS01-24G",
    vendor: "Tuya",
    description: "24GHz mmWave human presence sensor",

    exposes: [
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::illuminance(),
        e::numeric("dis_current", access::STATE).with_unit("cm").with_description("Current detection distance"),
        e::numeric("presence_delay", access::STATE_SET).with_unit("s").with_description("Presence delay").with_value_min(1).with_value_max(600),
        e::numeric("movesensitivity", access::STATE_SET).with_description("Move sensitivity").with_value_min(0).with_value_max(10),
        e::numeric("breathsensitivity", access::STATE_SET).with_description("Breath sensitivity").with_value_min(0).with_value_max(10),
        e::numeric("movedistance_max", access::STATE_SET).with_unit("cm").with_description("Move detection max distance").with_value_min(0).with_value_max(600),
        e::numeric("movedistance_min", access::STATE_SET).with_unit("cm").with_description("Move detection min distance").with_value_min(0).with_value_max(600),
        e::numeric("breathdistance_max", access::STATE_SET).with_unit("cm").with_description("Breath detection max distance").with_value_min(0).with_value_max(600),
        e::numeric("breathdistance_min", access::STATE_SET).with_unit("cm").with_description("Breath detection min distance").with_value_min(0).with_value_max(600),
        e::enum_("self_learning", access::STATE_SET, ["start", "stop"]).with_description("Self learning mode"),
        e::binary("restore_factory_setting", access::STATE_SET, true, false).with_description("Factory reset (behavior depends on firmware)"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [101, "presence", #{ from: |v, meta| if type_of(v) == "array" { v[0] == 0 } else { v == 0 } }],
            [12, "illuminance", "raw"],
            [102, "dis_current", #{ from: |v, meta| if type_of(v) == "array" { v.read_uint32_be(0) } else { v } }],
            [103, "presence_delay", "raw"],
            [105, "movesensitivity", "raw"],
            [107, "breathsensitivity", "raw"],
            [109, "movedistance_max", "raw"],
            [110, "movedistance_min", "raw"],
            [111, "breathdistance_max", "raw"],
            [112, "breathdistance_min", "raw"],
            [116, "self_learning", #{ lookup: #{ "start": tuya::enum_(0), "stop": tuya::enum_(1) } }],
            [117, "restore_factory_setting", "raw"],
        ]),
        extend(#{
            options: [e::numeric("measurement_poll_interval", access::SET).with_description("This device does not support reporting electric measurements so it is polled instead. The default poll interval is 60 seconds, set to -1 to disable.").with_value_min(-1)],
            poll: #{ interval: 60, option: "measurement_poll_interval", actions: [
                zcl::command("manuSpecificTuya", "dataQuery", #{  }, #{ endpoint: 1 }),
            ] },
        }),
    ],
});
