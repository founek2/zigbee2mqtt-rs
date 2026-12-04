// AwoX 110285 — Smart Home LED Light Bulb E27, ST64, dimmable
// Port of the zigbee-herdsman-converters definition (src/devices/awox.ts, "110285").

device(#{
    fingerprint: [
        #{ type: "Router", manufacturer_name: "AwoX", model_id: "TLSR82xx", endpoints: [#{ id: 1, profile_id: 260, device_id: 257, input_clusters: [0, 3, 4, 5, 6, 8, 768, 4096, 64599, 10], output_clusters: [6] }, #{ id: 3, profile_id: 4751, device_id: 257, input_clusters: [65360, 65361], output_clusters: [65360, 65361] }] },
    ],
    model: "110285",
    vendor: "AwoX",
    description: "Smart Home LED Light Bulb E27, ST64, dimmable",
    white_label: [
        #{ vendor: "EGLO", model: "110285" },
    ],

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["3", 3]] }),
        light(),
    ],
});
