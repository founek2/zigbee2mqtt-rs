// Zemismart ZIGBEE-B09-UK — Zigbee smart outlet universal socket with USB port
// Port of the zigbee-herdsman-converters definition (src/devices/zemismart.ts, "ZIGBEE-B09-UK").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_zigisuyh" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_v4mevirn" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_mlswgkc3" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_gazjngjl" },
    ],
    model: "ZIGBEE-B09-UK",
    vendor: "Zemismart",
    description: "Zigbee smart outlet universal socket with USB port",
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ power_outage_memory: true, endpoints: ["l1", "l2"] }),
    ],

    configure: [
        tuya::configure_magic_packet(),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        reporting::on_off(#{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 2 }),
    ],
});
