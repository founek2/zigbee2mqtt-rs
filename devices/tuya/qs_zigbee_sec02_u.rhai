// Tuya QS-Zigbee-SEC02-U — Zigbee 3.0 smart light switch module 2 gang
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "QS-Zigbee-SEC02-U").

device(#{
    fingerprint: [
        #{ model_id: "TS000F", manufacturer_name: "_TZ3000_m8f3z8ju" },
    ],
    model: "QS-Zigbee-SEC02-U",
    vendor: "Tuya",
    description: "Zigbee 3.0 smart light switch module 2 gang",
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ switch_type: true, endpoints: ["l1", "l2"] }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
    ],
});
