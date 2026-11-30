// Lidl HG06338 — Silvercrest 3 gang switch, with 4 USB (EU, FR, CZ, BS)
// Port of the zigbee-herdsman-converters definition (src/devices/lidl.ts, "HG06338").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_wzauvbcs" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_oznonj5q" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_1obwwnmq" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_4uf3d0ax" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_vzopcetz" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_vmpbygs5" },
    ],
    model: "HG06338",
    vendor: "Lidl",
    description: "Silvercrest 3 gang switch, with 4 USB (EU, FR, CZ, BS)",
    endpoints: #{ l1: 1, l2: 2, l3: 3 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ endpoints: ["l1", "l2", "l3"] }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
    ],
});
