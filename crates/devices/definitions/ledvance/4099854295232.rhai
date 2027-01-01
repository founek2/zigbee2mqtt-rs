// LEDVANCE 4099854295232 — SMART+ Plug indoor EU with energy meter 
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4099854295232").

import "local";

device(#{
    zigbee_model: ["PLUG EU EM T", "PLUG EU EM T, black"],
    model: "4099854295232",
    vendor: "LEDVANCE",
    description: "SMART+ Plug indoor EU with energy meter ",
    version: "0.0.1",
    white_label: [
        #{ vendor: "LEDVANCE", model: "4099854295256", description: "SMART+ Plug indoor EU with energy meter (Black)", fingerprint: [#{ model_id: "PLUG EU EM T, black" }] },
    ],
    ota: true,

    extend: [
        on_off(#{ configure_reporting: true }),
        electricity_meter(),
        local::silence_divisor_reporting(),
        identify(),
    ],
});
