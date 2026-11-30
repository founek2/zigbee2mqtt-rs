// Tuya SZT06 V2.0 — Smart mini temperature and humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "SZT06 V2.0").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZ3000_kkerjand" },
    ],
    model: "SZT06 V2.0",
    vendor: "Tuya",
    description: "Smart mini temperature and humidity sensor",

    extend: [
        temperature(),
        humidity(),
        identify(#{ is_sleepy: true }),
        battery(#{ voltage: true }),
    ],
});
