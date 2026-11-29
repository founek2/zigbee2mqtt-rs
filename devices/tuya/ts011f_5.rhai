// Tuya TS011F_5 — Power strip 5 gang
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS011F_5").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_cfnprab5" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_o005nuxx" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_gdyjfvgm" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_pl5v1yyy" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_djgzdba9" },
    ],
    model: "TS011F_5",
    vendor: "Tuya",
    description: "Power strip 5 gang",
    white_label: [
        #{ vendor: "UseeLink", model: "SM-0306E-2W", description: "4 gang switch, with USB", fingerprint: [#{ manufacturer_name: "_TZ3000_cfnprab5" }] },
        #{ vendor: "UseeLink", model: "SM-O301-AZ", description: "AU 4 plug 10A power board + USB", fingerprint: [#{ manufacturer_name: "_TZ3000_o005nuxx" }] },
        #{ vendor: "Lotus", model: "Ref 2117", description: "4 gang plug + 4 USB", fingerprint: [#{ manufacturer_name: "_TZ3000_djgzdba9" }] },
    ],
    endpoints: #{ l1: 1, l2: 2, l3: 3, l4: 4, l5: 5 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ power_outage_memory: true, child_lock: true, endpoints: ["l1", "l2", "l3", "l4", "l5"] }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::bind("genOnOff", #{ endpoint: 4 }),
        zcl::bind("genOnOff", #{ endpoint: 5 }),
    ],
});
