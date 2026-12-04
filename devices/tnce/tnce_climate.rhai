// TNCE TNCE_CLIMATE — Temperature and humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tnce.ts, "TNCE_CLIMATE").

device(#{
    fingerprint: [
        #{ type: "EndDevice", manufacturer_name: "TELINK", model_id: "TLSR82xx", endpoints: [#{ id: 1, profile_id: 260, device_id: 770, input_clusters: [0, 3, 32, 1026, 1029, 1], output_clusters: [25] }] },
    ],
    model: "TNCE_CLIMATE",
    vendor: "TNCE",
    description: "Temperature and humidity sensor",

    extend: [
        temperature(),
        humidity(),
        battery(),
    ],
});
