// Tuya TS0115 — Multiprise with 4 AC outlets and 2 USB super charging ports (10A or 16A)
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0115").

device(#{
    zigbee_model: ["TS0115"],
    model: "TS0115",
    vendor: "Tuya",
    description: "Multiprise with 4 AC outlets and 2 USB super charging ports (10A or 16A)",
    white_label: [
        #{ vendor: "UseeLink", model: "SM-SO306E/K/M" },
    ],
    endpoints: #{ l1: 1, l2: 2, l3: 3, l4: 4, l5: 7 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ endpoints: ["l1", "l2", "l3", "l4", "l5"] }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::bind("genOnOff", #{ endpoint: 4 }),
        zcl::bind("genOnOff", #{ endpoint: 7 }),
        zcl::read("genOnOff", ["onOff", "moesStartUpOnOff"], #{ endpoint: 1 }),
        zcl::read("genOnOff", ["onOff"], #{ endpoint: 2 }),
        zcl::read("genOnOff", ["onOff"], #{ endpoint: 3 }),
        zcl::read("genOnOff", ["onOff"], #{ endpoint: 4 }),
        zcl::read("genOnOff", ["onOff"], #{ endpoint: 7 }),
    ],
});
