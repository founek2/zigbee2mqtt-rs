// Tuya TS0601_switch_1_gang — 1 gang switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_switch_1_gang").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_ojtqawav" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_gbagoilo" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ojtqawav" },
    ],
    model: "TS0601_switch_1_gang",
    vendor: "Tuya",
    description: "1 gang switch",
    white_label: [
        #{ vendor: "Shawader", model: "SMKG-1KNL-US/TZB-W", description: "1 gang switch", fingerprint: [#{ manufacturer_name: "_TZE204_ojtqawav" }] },
    ],

    exposes: [
        e::switch_().set_access("state", access::STATE_SET),
    ],

    from_zigbee: [tuya::fz_legacy_switch()],
    to_zigbee: [tuya::tz_legacy_switch_state()],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
    ],
});
