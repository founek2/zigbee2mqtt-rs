// Tuya TS0601_switch_4_gang_2 — 4 gang switch with backlight
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_switch_4_gang_2").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_hewlydpz" },
    ],
    model: "TS0601_switch_4_gang_2",
    vendor: "Tuya",
    description: "4 gang switch with backlight",
    white_label: [
        #{ vendor: "Homeetec", model: "37022714", description: "4 Gang switch with backlight", fingerprint: [#{ manufacturer_name: "_TZE200_hewlydpz" }] },
    ],
    endpoints: #{ l1: 1, l2: 1, l3: 1, l4: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l1"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l2"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l3"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l4"),
        e::binary("backlight_mode", access::ALL, "ON", "OFF").with_description("Mode of the backlight").with_category("config"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_l1", "onOff"],
            [2, "state_l2", "onOff"],
            [3, "state_l3", "onOff"],
            [4, "state_l4", "onOff"],
            [7, "backlight_mode", "onOff"],
        ]),
    ],
});
