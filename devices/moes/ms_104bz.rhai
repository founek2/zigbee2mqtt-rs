// Moes MS-104BZ — Smart light switch module (2 gang)
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "MS-104BZ").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_pmz6mjyu" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_iv6ph5tr" },
    ],
    model: "MS-104BZ",
    vendor: "Moes",
    description: "Smart light switch module (2 gang)",
    white_label: [
        #{ vendor: "KnockautX", model: "FMS2C017", description: "2 gang switch", fingerprint: [#{ manufacturer_name: "_TZ3000_iv6ph5tr" }] },
    ],
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ endpoints: ["l1", "l2"] }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 2 }),
    ],
});
