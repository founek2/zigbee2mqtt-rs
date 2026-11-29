// Tuya _TZ3000_h1ipgkwn — 2 channel USB switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "_TZ3000_h1ipgkwn").

device(#{
    fingerprint: [
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_h1ipgkwn" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_tas0zemd" },
        #{ model_id: "TS0002", manufacturer_name: "_TZ3000_iwtv2jwo" },
    ],
    model: "_TZ3000_h1ipgkwn",
    vendor: "Tuya",
    description: "2 channel USB switch",
    white_label: [
        #{ vendor: "Hej", model: "BDS03G2", description: "2 gang switch", fingerprint: [#{ manufacturer_name: "_TZ3000_tas0zemd" }] },
    ],

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        on_off(#{ power_on_behavior: true, endpoint_names: ["l1", "l2"] }),
    ],
});
