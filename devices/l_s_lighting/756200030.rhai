// L&S Lighting 756200030 — Mec Driver module 4-channel Zigbee (12V)
// Port of the zigbee-herdsman-converters definition (src/devices/ls.ts, "756200030").

device(#{
    fingerprint: [
        #{ model_id: "Mec Driver module", sw_build_id: "3.12.25-026" },
        #{ model_id: "Mec Driver module", sw_build_id: "4.09.03-027" },
    ],
    model: "756200030",
    vendor: "L&S Lighting",
    description: "Mec Driver module 4-channel Zigbee (12V)",
    white_label: [
        #{ vendor: "L&S Lighting", model: "756200031", description: "Mec Driver module 4-channel Zigbee (24V)" },
    ],

    extend: [
        device_endpoints(#{ endpoints: [["11", 11], ["12", 12], ["13", 13], ["14", 14]] }),
        light(#{ endpoint_names: ["11", "12", "13", "14"], color_temp: #{ range: [153, 500] } }),
    ],
});
