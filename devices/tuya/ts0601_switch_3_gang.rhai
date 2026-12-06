// Tuya TS0601_switch_3_gang — 3 gang switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_switch_3_gang").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_kyfqmmyl" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_2hf7x9n3" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_atpwqgml" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_bynnczcb" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_atpwqgml" },
    ],
    model: "TS0601_switch_3_gang",
    vendor: "Tuya",
    description: "3 gang switch",
    white_label: [
        #{ vendor: "Nova Digital", model: "WS-US-ZB", description: "Interruptor touch Zigbee 3 Teclas" },
    ],
    endpoints: #{ l1: 1, l2: 1, l3: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l1"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l2"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l3"),
    ],

    from_zigbee: [tuya::fz_legacy_switch()],
    to_zigbee: [tuya::tz_legacy_switch_state()],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
    ],
});
