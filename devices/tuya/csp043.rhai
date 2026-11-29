// ClickSmart+ CSP043 — 1 gang switch module with neutral wire
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "CSP043").

device(#{
    fingerprint: [
        #{ model_id: "TS0003", manufacturer_name: "_TYZB01_u9kkqh5o" },
    ],
    model: "CSP043",
    vendor: "ClickSmart+",
    description: "1 gang switch module with neutral wire",

    extend: [
        on_off(#{ power_on_behavior: false }),
    ],
});
