// Candeo C-ZB-RD1P-REM — Zigbee rotary dimmer pro (remote mode)
// Port of the zigbee-herdsman-converters definition (src/devices/candeo.ts, "C-ZB-RD1P-REM").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "C-ZB-RD1P-REM", manufacturer_name: "Candeo" },
        #{ model_id: "C-ZB-RD1Pv2-REM", manufacturer_name: "Candeo" },
    ],
    model: "C-ZB-RD1P-REM",
    vendor: "Candeo",
    description: "Zigbee rotary dimmer pro (remote mode)",

    extend: [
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
