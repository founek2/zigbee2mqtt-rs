// Brun Holding Fire Fence — Stove guard for safe cooking
// Port of the zigbee-herdsman-converters definition (src/devices/brun_holding.ts, "Fire Fence").

device(#{
    zigbee_model: ["Power Control Unit"],
    model: "Fire Fence",
    vendor: "Brun Holding",
    description: "Stove guard for safe cooking",

    extend: [
        device_endpoints(#{ endpoints: [["main_switch", 1], ["short_override", 2]] }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["main_switch"], description: "Main relay switch" }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["short_override"], description: "Short override switch" }),
        electricity_meter(#{ endpoint_names: ["main_switch"], power: #{ multiplier: 1, divisor: 1 }, voltage: false, current: false }),
        battery(),
        temperature(),
    ],
});
