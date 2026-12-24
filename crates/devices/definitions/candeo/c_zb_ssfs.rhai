// Candeo C-ZB-SSFS — Smart switched fused spur
// Port of the zigbee-herdsman-converters definition (src/devices/candeo.ts, "C-ZB-SSFS").
//
// The definition's own `tzLocal.on_off` comes before `tzLocal.on_with_timed_off` with the same
// keys, so the latter is never used; only its `enforce_child_lock` option shows, as in herdsman.

import "local";

device(#{
    fingerprint: [
        #{ model_id: "C-ZB-SSFS", manufacturer_name: "Candeo" },
    ],
    model: "C-ZB-SSFS",
    vendor: "Candeo",
    description: "Smart switched fused spur",

    extend: [
        on_off(#{ power_on_behavior: false }),
        electricity_meter(#{ power: #{ min: 5, max: 300, change: 10, multiplier: 1, divisor: 1 }, voltage: #{ min: 5, max: 600, change: 5, multiplier: 1, divisor: 1 }, current: #{ min: 5, max: 900, change: 10, multiplier: 1, divisor: 1000 }, energy: #{ min: 5, max: 1800, change: 50, multiplier: 1, divisor: 100 } }),
    ],
    to_zigbee: [local::tz_on_off(), local::tz_on_with_timed_off(), local::tz_power_on_behavior(), local::tz_child_lock()],
    from_zigbee: [local::fz_power_on_behavior(), local::fz_child_lock()],
    exposes: [
        e::power_on_behavior(["off", "on", "previous"]),
        e::binary("child_lock", access::ALL, "LOCK", "UNLOCK")
            .with_description("Temporarily enables / disables physical input on the device until the next on command"),
    ],
    configure: [
        zcl::read("genOnOff", [0x8000], #{ endpoint: 1 }),
        zcl::read("genOnOff", [0x8002], #{ endpoint: 1 }),
    ],
});
