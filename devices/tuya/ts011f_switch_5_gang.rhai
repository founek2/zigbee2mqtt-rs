// Tuya TS011F_switch_5_gang — 2 gang 2 usb 1 wall ac outlet
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS011F_switch_5_gang").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_in5s3wn1" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_wbloefbf" },
    ],
    model: "TS011F_switch_5_gang",
    vendor: "Tuya",
    description: "2 gang 2 usb 1 wall ac outlet",
    white_label: [
        #{ vendor: "Milfra", model: "M11Z" },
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
