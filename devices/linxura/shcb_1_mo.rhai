// Linxura SHCB-1-MO — Aura 12-button smart controller
// Port of the zigbee-herdsman-converters definition (src/devices/linxura.ts, "SHCB-1-MO").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "Aura Smart Button", manufacturer_name: "Linxura" },
    ],
    model: "SHCB-1-MO",
    vendor: "Linxura",
    description: "Aura 12-button smart controller",

    extend: [
        local::linxura_button(12),
        battery(#{ percentage_reporting_config: #{ min: "1_HOUR", max: 0, change: 1 } }),
    ],
});
