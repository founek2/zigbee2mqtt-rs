// NodOn SIN-4-RS-20 — Roller shutter relay switch
// Port of the zigbee-herdsman-converters definition (src/devices/nodon.ts, "SIN-4-RS-20").
// Not ported: `nodonModernExtend.wiredInputBind` (the `wired_input_enabled` option, a self-bind of
// closuresWindowCovering on configure and when the option changes).

import "local";

device(#{
    zigbee_model: ["SIN-4-RS-20", "SIN-4-UNK"],
    model: "SIN-4-RS-20",
    vendor: "NodOn",
    description: "Roller shutter relay switch",
    version: "0.0.1",
    ota: true,
    endpoints: #{ "default": 1 },

    extend: [
        identify(),
        window_covering(#{ controls: ["tilt", "lift"], cover_mode: true }),
        numeric(#{ name: "calibration_vertical_run_time_up", unit: "10 ms", cluster: "closuresWindowCovering", attribute: #{ id: 1, type: 33 }, value_min: 0, value_max: 65535, scale: 1, access: "ALL", description: "Manuel calibration: Set vertical run time up of the roller shutter. Do not change it if your roller shutter is already calibrated.", manufacturer_code: 4747 }),
        numeric(#{ name: "calibration_vertical_run_time_down", unit: "10 ms", cluster: "closuresWindowCovering", attribute: #{ id: 2, type: 33 }, value_min: 0, value_max: 65535, scale: 1, access: "ALL", description: "Manuel calibration: Set vertical run time down of the roller shutter. Do not change it if your roller shutter is already calibrated.", manufacturer_code: 4747 }),
        numeric(#{ name: "calibration_rotation_run_time_up", unit: "ms", cluster: "closuresWindowCovering", attribute: #{ id: 3, type: 33 }, value_min: 0, value_max: 65535, scale: 1, access: "ALL", description: "Manuel calibration: Set rotation run time up of the roller shutter. Do not change it if your roller shutter is already calibrated.", manufacturer_code: 4747 }),
        numeric(#{ name: "calibration_rotation_run_time_down", unit: "ms", cluster: "closuresWindowCovering", attribute: #{ id: 4, type: 33 }, value_min: 0, value_max: 65535, scale: 1, access: "ALL", description: "Manuel calibration: Set rotation run time down of the roller shutter. Do not change it if your roller shutter is already calibrated.", manufacturer_code: 4747 }),
        binary(#{ name: "calibration_auto_adjust", cluster: "closuresWindowCovering", attribute: #{ id: 0x1002, type: 0x10 }, value_on: ["ON", 1], value_off: ["OFF", 0], description: "When ON (default), the device refines the calibration run times on every full up/down travel, overwriting manually set values. When OFF, the manually set run times are kept as is.", access: "ALL", entity_category: "config", manufacturer_code: 4747 }),
        local::switch_type_window_covering(),
    ],
});
