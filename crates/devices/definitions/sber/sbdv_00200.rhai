// Sber SBDV-00200 — Smart Wall Switch (optional neutral wire, two buttons)
// Port of the zigbee-herdsman-converters definition (src/devices/sber.ts, "SBDV-00200").
// Two switches (switch_1, switch_2) or, when configure finds endpoint 3's genBasic deviceEnabled
// set, a cover controller (cover): `device.meta.window_covering_enabled` picks the exposes.

import "local";
import "legacy";

device(#{
    fingerprint: [
        #{ model_id: "SBDV-00200", manufacturer_name: "SDevices" },
    ],
    model: "SBDV-00200",
    vendor: "Sber",
    description: "Smart Wall Switch (optional neutral wire, two buttons)",
    ota: true,

    // herdsman's dummy device gets the exposes of both modes
    exposes: |device, options| {
        if is_dummy_device(device) { return legacy::switch_exposes() + legacy::cover_exposes("state"); }
        if js_truthy(device.meta.window_covering_enabled) { legacy::cover_exposes("state") } else { legacy::switch_exposes() }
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
        local::neutral_presence(),
        local::power_profile(),
        local::led_indication_type(),
    ] + local::device_custom_diagnostic(3, 2),

    configure: legacy::switch_cover_configure(false),
});
