// Tuya TS0004_switch_module — 4 gang switch module
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0004_switch_module").

device(#{
    fingerprint: [
        #{ model_id: "TS0004", manufacturer_name: "_TZ3000_ltt60asa" },
        #{ model_id: "TS0004", manufacturer_name: "_TZ3000_mmkbptmx" },
        #{ model_id: "TS0004", manufacturer_name: "_TZ3000_liygxtcq" },
    ],
    model: "TS0004_switch_module",
    vendor: "Tuya",
    description: "4 gang switch module",
    white_label: [
        #{ vendor: "OXT", model: "SWTZ27" },
        #{ vendor: "RSH", model: "SB04-Zigbee", description: "4 gang switch", fingerprint: [#{ manufacturer_name: "_TZ3000_liygxtcq" }] },
    ],
    endpoints: #{ l1: 1, l2: 2, l3: 3, l4: 4 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ switch_type: true, endpoints: ["l1", "l2", "l3", "l4"] }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::bind("genOnOff", #{ endpoint: 4 }),
    ],
});
