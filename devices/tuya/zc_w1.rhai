// iHseno ZC-W1 — Temperature & humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZC-W1").

device(#{
    fingerprint: [
        #{ manufacturer_name: "Zbeacon", model_id: "TS0203", endpoints: [#{ id: 1, profile_id: 260, device_id: 770, input_clusters: [0, 3, 1, 32, 1026, 1029], output_clusters: [25] }] },
        #{ manufacturer_name: "Zbeacon", model_id: "TS0202", endpoints: [#{ id: 1, profile_id: 260, device_id: 770, input_clusters: [0, 3, 1, 32, 1026, 1029], output_clusters: [25] }] },
    ],
    model: "ZC-W1",
    vendor: "iHseno",
    description: "Temperature & humidity sensor",

    extend: [
        temperature(),
        humidity(),
        battery(),
    ],
});
