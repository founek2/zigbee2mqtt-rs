// Candeo C-ZB-DM204v2 — Zigbee micro smart dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/candeo.ts, "C-ZB-DM204v2").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "C-ZB-DM204V2", manufacturer_name: "Candeo" },
        #{ model_id: "C-ZB-DM204v2", manufacturer_name: "Candeo" },
    ],
    model: "C-ZB-DM204v2",
    vendor: "Candeo",
    description: "Zigbee micro smart dimmer",

    extend: [
        light(#{ configure_reporting: true, level_reporting_config: #{ min: 1, max: 3600, change: 1 }, level_config: #{ features: ["on_off_transition_time", "on_level", "current_level_startup"] }, effect: false }),
        electricity_meter(#{ power: #{ min: 10, max: 600, change: 50 }, voltage: #{ min: 10, max: 600, change: 500 }, current: #{ min: 10, max: 600, change: 500 }, energy: #{ min: 10, max: 1800, change: 360000 } }),
    ],
    from_zigbee: [local::fz_switch_type(), local::fz_minimum_brightness_level()],
    to_zigbee: [local::tz_switch_type(), local::tz_minimum_brightness_level()],
    exposes: local::dimmer_exposes(),
    configure: local::configure_dimmer(),
});
