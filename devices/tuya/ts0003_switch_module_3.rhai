// Tuya TS0003_switch_module_3 — 3 gang switch module
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0003_switch_module_3").

device(#{
    fingerprint: [
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_pf7swkqp" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_ly9apzky" },
    ],
    model: "TS0003_switch_module_3",
    vendor: "Tuya",
    description: "3 gang switch module",
    white_label: [
        #{ vendor: "RSH", model: "SB03-Zigbee", description: "3 gang switch module", fingerprint: [#{ manufacturer_name: "_TZ3000_pf7swkqp" }] },
        #{ vendor: "Tuya", model: "QS-Zigbee-S10-3C", description: "3 gang switch module", fingerprint: [#{ manufacturer_name: "_TZ3000_ly9apzky" }] },
        #{ vendor: "Auronen", model: "Zigbee-3C" },
    ],
    endpoints: #{ l1: 1, l2: 2, l3: 3 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ switch_type: true, power_outage_memory: #{ if_manufacturer: ["_TZ3000_ly9apzky"] }, endpoints: ["l1", "l2", "l3"] }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
    ],
});
