// Sber SBDV-00199 — Smart Wall Switch (with neutral, two buttons)
// Port of the zigbee-herdsman-converters definition (src/devices/sber.ts, "SBDV-00199").
// Two switches (switch_1, switch_2) or, when configure finds endpoint 3's genBasic deviceEnabled
// set, a cover controller (cover): `device.meta.window_covering_enabled` picks the exposes.

import "local";
import "legacy";

device(#{
    fingerprint: [
        #{ model_id: "SBDV-00199", manufacturer_name: "SDevices" },
    ],
    model: "SBDV-00199",
    vendor: "Sber",
    description: "Smart Wall Switch (with neutral, two buttons)",
    ota: true,

    // herdsman's dummy device gets the switch exposes; its cover state expose is named "State"
    exposes: |device, options| {
        if !is_dummy_device(device) && js_truthy(device.meta.window_covering_enabled) { return legacy::cover_exposes("State"); }
        legacy::switch_exposes()
    },

    from_zigbee: legacy::switch_cover_from_zigbee(),
    to_zigbee: legacy::switch_cover_to_zigbee(),

    extend: [
        device_endpoints(#{ endpoints: [["switch_1", 1], ["switch_2", 2], ["cover", 3]] }),
        local::sdevices_cluster(),
        local::ha_diagnostic_cluster(),
        local::gen_on_off_cluster(),
        local::closures_window_covering_cluster(),
        local::child_lock(),
        local::device_info(),
    ] + local::device_custom_diagnostic(3, 2),

    // childLock isn't supported by early firmware
    configure: legacy::switch_cover_configure(true),
});
