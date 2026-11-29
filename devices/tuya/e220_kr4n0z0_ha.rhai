// Tuya E220-KR4N0Z0-HA — Multiprise with 4 AC outlets and 2 USB super charging ports (16A)
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "E220-KR4N0Z0-HA").

device(#{
    zigbee_model: ["E220-KR4N0Z0-HA", "JZ-ZB-004"],
    model: "E220-KR4N0Z0-HA",
    vendor: "Tuya",
    description: "Multiprise with 4 AC outlets and 2 USB super charging ports (16A)",
    white_label: [
        #{ vendor: "LELLKI", model: "WP33-EU" },
    ],
    endpoints: #{ l1: 1, l2: 2, l3: 3, l4: 4 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
        e::switch_().with_endpoint("l3"),
        e::switch_().with_endpoint("l4"),
    ],

    from_zigbee: [fz::on_off_skip_duplicate_transaction()],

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
    ],
});
