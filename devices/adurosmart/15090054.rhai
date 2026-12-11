// AduroSmart 15090054 — ERIA Wireless Scene Remote Switch
// Port of the zigbee-herdsman-converters definition (src/devices/adurosmart.ts, "15090054").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "ADUROLIGHT_CSC", manufacturer_name: "AduroSmart ERIA" },
        #{ model_id: "ADUROLIGHT_CSC", manufacturer_name: "ERIA" },
        #{ model_id: "ADUROLIGHT_CSC", manufacturer_name: "AduroSmart Eria" },
    ],
    model: "15090054",
    vendor: "AduroSmart",
    description: "ERIA Wireless Scene Remote Switch",

    extend: [
        local::remote_key_cluster(),
        local::scene_remote(),
    ],
});
