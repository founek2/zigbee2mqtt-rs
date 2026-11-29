// Tuya TS0006 — 6 gang switch module with neutral wire
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0006").

device(#{
    zigbee_model: ["TS0006"],
    model: "TS0006",
    vendor: "Tuya",
    description: "6 gang switch module with neutral wire",
    white_label: [
        #{ vendor: "AVATTO", model: "TS0006_1", description: "4 gang switch module with neutral wire and socket", fingerprint: [#{ manufacturer_name: "_TZ3000_cvis4qmw" }] },
    ],
    endpoints: #{ l1: 1, l2: 2, l3: 3, l4: 4, l5: 5, l6: 6 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
        e::switch_().with_endpoint("l3"),
        e::switch_().with_endpoint("l4"),
        e::switch_().with_endpoint("l5"),
        e::switch_().with_endpoint("l6"),
    ],

    extend: [
        tuya::base(),
        tuya::on_off(#{}),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::bind("genOnOff", #{ endpoint: 4 }),
        zcl::bind("genOnOff", #{ endpoint: 5 }),
        zcl::bind("genOnOff", #{ endpoint: 6 }),
    ],
});
