// Zemismart TB25 — Smart light switch and socket - 2 gang with neutral wire
// Port of the zigbee-herdsman-converters definition (src/devices/zemismart.ts, "TB25").

device(#{
    fingerprint: [
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_vjhcenzo" },
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_f09j9qjb" },
    ],
    model: "TB25",
    vendor: "Zemismart",
    description: "Smart light switch and socket - 2 gang with neutral wire",
    endpoints: #{ left: 1, center: 2, right: 3 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ endpoints: ["left", "center", "right"] }),
    ],

    configure: [
        tuya::configure_magic_packet(),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        reporting::on_off(#{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        reporting::on_off(#{ endpoint: 3 }),
    ],
});
