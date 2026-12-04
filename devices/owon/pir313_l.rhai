// OWON PIR313-L — Light sensor
// Port of the zigbee-herdsman-converters definition (src/devices/owon.ts, "PIR313-L").

device(#{
    fingerprint: [
        #{ model_id: "PIR313", manufacturer_name: "OWON", endpoints: [#{ id: 2, profile_id: 260, device_id: 262, input_clusters: [1, 0, 3, 1024], output_clusters: [3] }] },
    ],
    model: "PIR313-L",
    vendor: "OWON",
    description: "Light sensor",

    extend: [
        illuminance(#{ reporting: #{ min: 300, max: 3600, change: 100 } }),
    ],
});
