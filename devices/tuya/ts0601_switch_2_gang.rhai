// Tuya TS0601_switch_2_gang — 2 gang switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_switch_2_gang").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_nkjintbl" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ji1gn7rw" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_3t91nb6k" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_wvovwe9h" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_wvovwe9h" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_3t91nb6k" },
    ],
    model: "TS0601_switch_2_gang",
    vendor: "Tuya",
    description: "2 gang switch",
    endpoints: #{ l1: 1, l2: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l1"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l2"),
    ],

    from_zigbee: [tuya::fz_legacy_switch()],
    to_zigbee: [tuya::tz_legacy_switch_state()],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::for_endpoints([2], [zcl::bind("genOnOff", #{ endpoint: 2 })]),
    ],
});
