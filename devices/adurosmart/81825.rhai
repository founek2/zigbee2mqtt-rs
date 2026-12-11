// AduroSmart 81825 — ERIA Wireless Dimming Remote Switch
// Port of the zigbee-herdsman-converters definition (src/devices/adurosmart.ts, "81825").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "Adurolight_NCC", manufacturer_name: "AduroSmart ERIA" },
        #{ model_id: "Adurolight_NCC", manufacturer_name: "ERIA" },
        #{ model_id: "Adurolight_NCC", manufacturer_name: "AduroSmart Eria" },
    ],
    model: "81825",
    vendor: "AduroSmart",
    description: "ERIA Wireless Dimming Remote Switch",

    extend: [
        local::remote_key_cluster(),
        local::dimmer_remote(),
    ],
});
