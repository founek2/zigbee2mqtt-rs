// Tuya TS011F_3_gang — 3 gang wall ac outlet
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS011F_3_gang").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_dlug3kbc" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_9tg32trw" },
    ],
    model: "TS011F_3_gang",
    vendor: "Tuya",
    description: "3 gang wall ac outlet",
    white_label: [
        #{ vendor: "Mifra", model: "KS-604S", description: "2 gang wall outlet, with USB", fingerprint: [#{ manufacturer_name: "_TZ3000_9tg32trw" }] },
    ],
    endpoints: #{ l1: 1, l2: 2, l3: 3 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ power_outage_memory: true, child_lock: true, on_off_countdown: true, endpoints: ["l1", "l2", "l3"] }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
    ],
});
