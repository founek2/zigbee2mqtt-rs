// Tuya TS0002_limited — 2 gang switch module
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0002_limited").

device(#{
    fingerprint: [
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_fisb3ajo" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_5gey1ohx" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_mtnpt6ws" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_sjb7pafq" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_mufwv0ry" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_54hjn4vs" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_aa5t61rh" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_in5qxhtt" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_ogpla3lh" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_i9w5mehz" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_dershnvx" },
    ],
    model: "TS0002_limited",
    vendor: "Tuya",
    description: "2 gang switch module",
    white_label: [
        #{ vendor: "AVATTO", model: "ZWSM16-2", description: "2 gang switch module", fingerprint: [#{ manufacturer_name: "_TZ3000_mtnpt6ws" }, #{ manufacturer_name: "_TZ3000_sjb7pafq" }] },
        #{ vendor: "PSMART", model: "T442", description: "2 gang switch module", fingerprint: [#{ manufacturer_name: "_TZ3000_mufwv0ry" }] },
        #{ vendor: "Lonsonho", model: "X702A", description: "2 gang switch with backlight", fingerprint: [#{ manufacturer_name: "_TZ3000_54hjn4vs" }, #{ manufacturer_name: "_TZ3000_aa5t61rh" }] },
        #{ vendor: "Homeetec", model: "37022463-1", description: "2 Gang switch with backlight", fingerprint: [#{ manufacturer_name: "_TZ3000_in5qxhtt" }] },
        #{ vendor: "RoomsAI", model: "37022463-2", description: "2 Gang switch with backlight", fingerprint: [#{ manufacturer_name: "_TZ3000_ogpla3lh" }] },
        #{ vendor: "Rely Electronics", model: "_TZ3000_dershnvx", description: "2 gang, no neutral, switch with backlight", fingerprint: [#{ manufacturer_name: "_TZ3000_dershnvx" }] },
    ],
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ switch_type: true, on_off_countdown: true, indicator_mode: true, backlight_mode_off_on: #{ unless_manufacturer: ["_TZ3000_dershnvx"] }, power_on_behavior2: #{ if_manufacturer: ["_TZ3000_dershnvx", "_TZ3000_mtnpt6ws", "_TZ3000_sjb7pafq"] }, endpoints: ["l1", "l2"] }),
    ],

    configure: [
        tuya::configure_magic_packet(),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
    ],
});
