// NodOn SIN-4-RS-20_PRO — Roller shutter relay switch
// Port of the zigbee-herdsman-converters definition (src/devices/nodon.ts, "SIN-4-RS-20_PRO").

import "local";

device(#{
    zigbee_model: ["SIN-4-RS-20_PRO"],
    model: "SIN-4-RS-20_PRO",
    vendor: "NodOn",
    description: "Roller shutter relay switch",
    ota: true,

    extend: [
        window_covering(#{ controls: ["tilt", "lift"], cover_mode: true }),
        numeric(#{ name: "calibration_vertical_run_time_up", unit: "10 ms", cluster: "closuresWindowCovering", attribute: #{ id: 1, type: 33 }, value_min: 0, value_max: 65535, scale: 1, access: "ALL", description: "Manuel calibration: Set vertical run time up of the roller shutter. Do not change it if your roller shutter is already calibrated.", manufacturer_code: 4747 }),
        numeric(#{ name: "calibration_vertical_run_time_down", unit: "10 ms", cluster: "closuresWindowCovering", attribute: #{ id: 2, type: 33 }, value_min: 0, value_max: 65535, scale: 1, access: "ALL", description: "Manuel calibration: Set vertical run time down of the roller shutter. Do not change it if your roller shutter is already calibrated.", manufacturer_code: 4747 }),
        numeric(#{ name: "calibration_rotation_run_time_up", unit: "ms", cluster: "closuresWindowCovering", attribute: #{ id: 3, type: 33 }, value_min: 0, value_max: 65535, scale: 1, access: "ALL", description: "Manuel calibration: Set rotation run time up of the roller shutter. Do not change it if your roller shutter is already calibrated.", manufacturer_code: 4747 }),
        numeric(#{ name: "calibration_rotation_run_time_down", unit: "ms", cluster: "closuresWindowCovering", attribute: #{ id: 4, type: 33 }, value_min: 0, value_max: 65535, scale: 1, access: "ALL", description: "Manuel calibration: Set rotation run time down of the roller shutter. Do not change it if your roller shutter is already calibrated.", manufacturer_code: 4747 }),
        local::switch_type_window_covering(),
    ],
});
