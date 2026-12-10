// Weiser 9GED21500-005 — SmartCode 10 Touch
// Port of the zigbee-herdsman-converters definition (src/devices/weiser.ts, "9GED21500-005").

device(#{
    zigbee_model: ["SMARTCODE_DEADBOLT_10T"],
    model: "9GED21500-005",
    vendor: "Weiser",
    description: "SmartCode 10 Touch",
    endpoints: #{ "default": 2 },

    extend: [
        lock(#{ pin_code_count: 30, read_pin_code_on_programming_event: true }),
        battery(),
    ],
});
