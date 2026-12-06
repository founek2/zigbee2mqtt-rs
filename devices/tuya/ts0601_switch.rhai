// Tuya TS0601_switch — 1, 2, 3 or 4 gang switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_switch").

device(#{
    zigbee_model: ["qnazj70", "kjintbl"],
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_oisqyl4o" },
        #{ model_id: "TS0601", manufacturer_name: "_TZ3000_uim07oem" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_js3mgbjb" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_7deq70b8" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_ptaqh9tk" },
    ],
    model: "TS0601_switch",
    vendor: "Tuya",
    description: "1, 2, 3 or 4 gang switch",
    white_label: [
        #{ vendor: "Norklmes", model: "MKS-CM-W5" },
        #{ vendor: "Somgoms", model: "ZSQB-SMB-ZB" },
        #{ vendor: "Moes", model: "WS-EUB1-ZG" },
        #{ vendor: "AVATTO", model: "ZGB-WS-EU" },
    ],
    endpoints: #{ l1: 1, l2: 1, l3: 1, l4: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l1"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l2"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l3"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l4"),
    ],

    from_zigbee: [tuya::fz_legacy_switch()],
    to_zigbee: [tuya::tz_legacy_switch_state()],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::for_endpoints([2], [zcl::bind("genOnOff", #{ endpoint: 2 })]),
        zcl::for_endpoints([3], [zcl::bind("genOnOff", #{ endpoint: 3 })]),
        zcl::for_endpoints([4], [zcl::bind("genOnOff", #{ endpoint: 4 })]),
    ],
});
