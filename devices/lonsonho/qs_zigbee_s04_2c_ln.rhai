// Lonsonho QS-Zigbee-S04-2C-LN — 2 gang switch module with neutral wire
// Port of the zigbee-herdsman-converters definition (src/devices/lonsonho.ts, "QS-Zigbee-S04-2C-LN").

device(#{
    fingerprint: [
        #{ model_id: "TS0003", manufacturer_name: "_TYZB01_zsl6z0pw" },
        #{ model_id: "TS0003", manufacturer_name: "_TYZB01_uqkphoed" },
    ],
    model: "QS-Zigbee-S04-2C-LN",
    vendor: "Lonsonho",
    description: "2 gang switch module with neutral wire",
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
    ],

    from_zigbee: [fz::on_off()],
    to_zigbee: [tz::TYZB01_on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
    ],
});
