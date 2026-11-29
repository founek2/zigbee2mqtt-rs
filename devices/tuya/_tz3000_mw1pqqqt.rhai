// Tuya _TZ3000_mw1pqqqt — 3 channel USB switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "_TZ3000_mw1pqqqt").

device(#{
    fingerprint: [
        #{ model_id: "TS0003", manufacturer_name: "_TZ3000_mw1pqqqt" },
    ],
    model: "_TZ3000_mw1pqqqt",
    vendor: "Tuya",
    description: "3 channel USB switch",
    endpoints: #{ l1: 1, l2: 2, l3: 3 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ switch_type: false, indicator_mode: false, on_off_countdown: true, endpoints: ["l1", "l2", "l3"] }),
    ],
});
