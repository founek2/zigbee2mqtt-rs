// AOYAN AY301Z-2CH — 2 gang wall switch module
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "AY301Z-2CH").

device(#{
    zigbee_model: ["AY301Z-2CH"],
    fingerprint: [
        #{ model_id: "AY301Z-2CH", manufacturer_name: "AOYAN" },
    ],
    model: "AY301Z-2CH",
    vendor: "AOYAN",
    description: "2 gang wall switch module",

    extend: [
        tuya::base(),
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        tuya::on_off(#{ switch_type: true, on_off_countdown: true, endpoints: ["l1", "l2"] }),
    ],

    configure: [
        tuya::configure_magic_packet(),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        reporting::on_off(#{ endpoint: 2 }),
    ],
});
