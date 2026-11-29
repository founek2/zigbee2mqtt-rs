// Tuya TS0014 — Smart light switch - 4 gang without neutral wire
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0014").

device(#{
    zigbee_model: ["TS0014"],
    model: "TS0014",
    vendor: "Tuya",
    description: "Smart light switch - 4 gang without neutral wire",
    white_label: [
        #{ vendor: "TUYATEC", model: "GDKES-04TZXD" },
        #{ vendor: "Vizo", model: "VZ-221S", description: "Smart light switch - 1 gang without neutral wire", fingerprint: [#{ manufacturer_name: "_TZ3210_qjvi92wz" }] },
        #{ vendor: "Vizo", model: "VZ-222S", description: "Smart light switch - 2 gang without neutral wire", fingerprint: [#{ manufacturer_name: "_TZ3210_w3hl6rao" }] },
        #{ vendor: "Vizo", model: "VZ-223S", description: "Smart light switch - 3 gang without neutral wire", fingerprint: [#{ manufacturer_name: "_TZ3210_z4hgsevd" }] },
        #{ vendor: "MakeGood", model: "MG-ZG04W/B/G" },
        #{ vendor: "Mercator Ikuü", model: "SSW04" },
    ],
    endpoints: #{ l1: 1, l2: 2, l3: 3, l4: 4 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ backlight_mode_low_medium_high: true, endpoints: ["l1", "l2", "l3", "l4"] }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::optional(zcl::bind("genOnOff", #{ endpoint: 1 })),
        zcl::optional(zcl::bind("genOnOff", #{ endpoint: 2 })),
        zcl::optional(zcl::bind("genOnOff", #{ endpoint: 3 })),
        zcl::optional(zcl::bind("genOnOff", #{ endpoint: 4 })),
        zcl::set_power_source("Mains (single phase)"),
    ],
});
