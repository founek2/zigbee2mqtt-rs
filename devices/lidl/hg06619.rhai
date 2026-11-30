// Lidl HG06619 — Silvercrest outdoor plug
// Port of the zigbee-herdsman-converters definition (src/devices/lidl.ts, "HG06619").

device(#{
    fingerprint: [
        #{ model_id: "TS0101", manufacturer_name: "_TZ3000_pnzfdr9y" },
    ],
    model: "HG06619",
    vendor: "Lidl",
    description: "Silvercrest outdoor plug",

    extend: [
        tuya::base(),
        tuya::on_off(#{}),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
    ],
});
