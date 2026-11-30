// Tuya TS0601_switch_6_gang — 6 gang switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_switch_6_gang").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_mwvfvw8g" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_wnp4d4va" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_cduqh1l0" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_cduqh1l0" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_emxxanvi" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_g4au0afs" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_w1wwxoja" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_lmgrbuwf" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_wskr3up8" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_gxbdnfrh" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_g1enhdsi" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_r731zlxk" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_znkkcauq" },
    ],
    model: "TS0601_switch_6_gang",
    vendor: "Tuya",
    description: "6 gang switch",
    white_label: [
        #{ vendor: "Mercator Ikuü", model: "SSW06G", description: "6 Gang switch", fingerprint: [#{ manufacturer_name: "_TZE200_wnp4d4va" }] },
        #{ vendor: "Nova Digital", model: "NTZB-04-W-B", description: "4 gang switch with 2 gang socket 4x4", fingerprint: [#{ manufacturer_name: "_TZE204_lmgrbuwf" }] },
        #{ vendor: "Nova Digital", model: "FZB-6", description: "6 gang switch 4x4", fingerprint: [#{ manufacturer_name: "_TZE204_wskr3up8" }] },
        #{ vendor: "Nova Digital", model: "SA-6", description: "Safira smart switch - 6 gang", fingerprint: [#{ manufacturer_name: "_TZE204_gxbdnfrh" }] },
        #{ vendor: "Ekaza", model: "EKAT-T3074-6WZ", description: "6 gang switch", fingerprint: [#{ manufacturer_name: "_TZE284_g1enhdsi" }] },
        #{ vendor: "Ekaza", model: "EKGD-T4085P-4Z", description: "4 gang switch with 2 gang socket 4x4", fingerprint: [#{ manufacturer_name: "_TZE284_znkkcauq" }] },
    ],
    endpoints: #{ l1: 1, l2: 1, l3: 1, l4: 1, l5: 1, l6: 1 },
    multi_endpoint: true,

    exposes: [
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l1"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l2"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l3"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l4"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l5"),
        e::switch_().set_access("state", access::STATE_SET).with_endpoint("l6"),
        e::enum_("power_on_behavior", access::ALL, ["off", "on", "previous"]).with_description("Power on behavior state").with_category("config"),
        e::enum_("indicator_mode", access::ALL, ["none", "relay", "pos"]).with_description("Mode of the indicator light").with_category("config"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state_l1", "onOff"],
            [2, "state_l2", "onOff"],
            [3, "state_l3", "onOff"],
            [4, "state_l4", "onOff"],
            [5, "state_l5", "onOff"],
            [6, "state_l6", "onOff"],
            [14, "power_on_behavior", #{ lookup: #{ "off": tuya::enum_(0), "on": tuya::enum_(1), "memory": tuya::enum_(2) } }],
            [15, "indicator_mode", #{ lookup: #{ "none": tuya::enum_(0), "relay": tuya::enum_(1), "pos": tuya::enum_(2) } }],
        ]),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::set_power_source("Mains (single phase)"),
    ],
});
