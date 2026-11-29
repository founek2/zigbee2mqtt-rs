// ClickSmart+ CSP042 — 2 gang switch module without neutral wire
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "CSP042").

device(#{
    fingerprint: [
        #{ model_id: "TS0012", manufacturer_name: "_TZ3000_biakwrag" },
    ],
    model: "CSP042",
    vendor: "ClickSmart+",
    description: "2 gang switch module without neutral wire",
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,
    multi_endpoint_skip: ["power_on_behavior"],

    extend: [
        tuya::base(),
        tuya::on_off(#{ switch_type: false, endpoints: ["l1", "l2"] }),
    ],
});
