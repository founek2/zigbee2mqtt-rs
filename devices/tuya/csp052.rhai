// ClickSmart+ CSP052 — 2 gang smart dimmer switch module without neutral
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "CSP052").

device(#{
    fingerprint: [
        #{ model_id: "TS110F", manufacturer_name: "_TZ3000_hexqj6ls" },
    ],
    model: "CSP052",
    vendor: "ClickSmart+",
    description: "2 gang smart dimmer switch module without neutral",
    multi_endpoint: true,

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        light(#{ power_on_behavior: false, endpoint_names: ["l1", "l2"], configure_reporting: true }),
    ],
});
