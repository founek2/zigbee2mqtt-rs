// Tuya TS0108 — Socket with 2 USB
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0108").

device(#{
    fingerprint: [
        #{ model_id: "TS0108", manufacturer_name: "_TYZB01_7yidyqxd" },
    ],
    model: "TS0108",
    vendor: "Tuya",
    description: "Socket with 2 USB",
    disable_default_response: true,
    white_label: [
        #{ vendor: "Larkkey", model: "PS580" },
    ],
    endpoints: #{ l1: 1, l2: 7 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
    ],

    extend: [
        tuya::base(),
        tuya::on_off(#{}),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 7 }),
    ],
});
