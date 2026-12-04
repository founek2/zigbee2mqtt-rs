// Nue / 3A NUE-AUWZO2 — Smart Zigbee double power point
// Port of the zigbee-herdsman-converters definition (src/devices/nue_3a.ts, "NUE-AUWZO2").

device(#{
    fingerprint: [
        #{ type: "Router", manufacturer_name: "3A Smart Home DE", model_id: "LXN-2S27LX1.0", endpoints: [#{ id: 1, profile_id: 49246, device_id: 0, input_clusters: [0, 4, 3, 6, 5, 4096, 8], output_clusters: [0] }, #{ id: 2, profile_id: 49246, device_id: 0, input_clusters: [0, 4, 3, 6, 5, 4096, 8], output_clusters: [0] }] },
    ],
    model: "NUE-AUWZO2",
    vendor: "Nue / 3A",
    description: "Smart Zigbee double power point",

    extend: [
        device_endpoints(#{ endpoints: [["left", 1], ["right", 2]] }),
        on_off(#{ endpoint_names: ["left", "right"] }),
    ],
});
