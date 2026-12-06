// Lonsonho X713A — 3 gang switch
// Port of the zigbee-herdsman-converters definition (src/devices/lonsonho.ts, "X713A").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_fqytfymk" },
    ],
    model: "X713A",
    vendor: "Lonsonho",
    description: "3 gang switch",
    endpoints: #{ l1: 1, l2: 1, l3: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l1"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l2"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l3"),
    ],

    from_zigbee: [tuya::fz_legacy_switch()],
    to_zigbee: [tuya::tz_legacy_switch_state()],
});
