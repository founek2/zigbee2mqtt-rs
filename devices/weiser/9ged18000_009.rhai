// Weiser 9GED18000-009 — SmartCode 10
// Port of the zigbee-herdsman-converters definition (src/devices/weiser.ts, "9GED18000-009").

device(#{
    zigbee_model: ["SMARTCODE_DEADBOLT_10"],
    model: "9GED18000-009",
    vendor: "Weiser",
    description: "SmartCode 10",
    endpoints: #{ "default": 2 },

    extend: [
        lock(#{ pin_code_count: 30, read_pin_code_on_programming_event: true }),
        battery(),
    ],
});
