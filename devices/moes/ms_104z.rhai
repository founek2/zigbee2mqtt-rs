// Moes MS-104Z — Smart light switch module (1 gang)
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "MS-104Z").

device(#{
    fingerprint: [
        #{ model_id: "TS0121", manufacturer_name: "_TYZB01_iuepbmpv" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_zmy1waw6" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_bkfe0bab" },
    ],
    model: "MS-104Z",
    vendor: "Moes",
    description: "Smart light switch module (1 gang)",

    extend: [
        tuya::base(),
        tuya::on_off(#{}),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::optional(zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 })),
    ],
});
