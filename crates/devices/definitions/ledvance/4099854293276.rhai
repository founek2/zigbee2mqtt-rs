// LEDVANCE 4099854293276 — SMART+ Compact outdoor plug EU with energy meter
// Port of the zigbee-herdsman-converters definition (src/devices/ledvance.ts, "4099854293276").

import "local";

device(#{
    zigbee_model: ["PLUG COMPACT OUTDOOR EU EM T", "PLUG COMPACT EU EM T"],
    model: "4099854293276",
    vendor: "LEDVANCE",
    description: "SMART+ Compact outdoor plug EU with energy meter",
    version: "0.0.1",
    ota: true,

    extend: [
        on_off(#{ configure_reporting: true }),
        electricity_meter(),
        local::silence_divisor_reporting(),
        identify(),
    ],
});
