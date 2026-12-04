// AwoX 33955 — LED light with color temperature
// Port of the zigbee-herdsman-converters definition (src/devices/awox.ts, "33955").

device(#{
    zigbee_model: ["EGLO_ZM_TW"],
    fingerprint: [
        #{ type: "Router", manufacturer_name: "AwoX", model_id: "TLSR82xx", endpoints: [#{ id: 1, profile_id: 260, device_id: 268, input_clusters: [0, 3, 4, 5, 6, 8, 768, 4096], output_clusters: [6, 25] }, #{ id: 3, profile_id: 49152, device_id: 268, input_clusters: [65360, 65361], output_clusters: [65360, 65361] }] },
    ],
    model: "33955",
    vendor: "AwoX",
    description: "LED light with color temperature",
    white_label: [
        #{ vendor: "EGLO", model: "900316" },
        #{ vendor: "EGLO", model: "900317" },
        #{ vendor: "EGLO", model: "900053" },
    ],

    extend: [
        light(#{ color_temp: #{ range: [153, 370] } }),
    ],
});
