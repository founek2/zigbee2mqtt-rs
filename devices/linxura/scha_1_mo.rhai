// Linxura SCHA-1-MO — 4-button smart controller
// Port of the zigbee-herdsman-converters definition (src/devices/linxura.ts, "SCHA-1-MO").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "Smart Controller", manufacturer_name: "Linxura" },
    ],
    model: "SCHA-1-MO",
    vendor: "Linxura",
    description: "4-button smart controller",

    extend: [
        local::linxura_button(4),
    ],
});
