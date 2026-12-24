// Candeo C-ZB-RD1P-DPM — Zigbee rotary dimmer pro (dual purpose mode)
// Port of the zigbee-herdsman-converters definition (src/devices/candeo.ts, "C-ZB-RD1P-DPM").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "C-ZB-RD1P-DPM", manufacturer_name: "Candeo" },
        #{ model_id: "C-ZB-RD1Pv2-DPM", manufacturer_name: "Candeo" },
    ],
    model: "C-ZB-RD1P-DPM",
    vendor: "Candeo",
    description: "Zigbee rotary dimmer pro (dual purpose mode)",

    extend: [
        light(#{ level_config: #{ features: ["on_level", "current_level_startup", "on_transition_time", "off_transition_time"] }, configure_reporting: true, level_reporting_config: #{ min: 1, max: 3600, change: 1 }, power_on_behavior: true, effect: false }),
        electricity_meter(#{ power: #{ min: 5, max: 300, change: 10 }, voltage: #{ min: 5, max: 600, change: 500 }, current: #{ min: 5, max: 900, change: 10 }, energy: #{ min: 5, max: 1800, change: 50 } }),
        local::release_command(),
    ],
    from_zigbee: [local::fz_knob_rotation(), local::fz_knob_press()],
    to_zigbee: [],
    exposes: [
        local::knob_actions_expose(),
    ],
    configure: local::bind_knob(),
});
