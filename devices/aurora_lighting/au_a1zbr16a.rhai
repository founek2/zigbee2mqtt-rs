// Aurora Lighting AU-A1ZBR16A — Aurora Smart Inline Relay
// Port of the zigbee-herdsman-converters definition (src/devices/aurora_lighting.ts, "AU-A1ZBR16A").

device(#{
    zigbee_model: ["Smart16ARelay51AU"],
    model: "AU-A1ZBR16A",
    vendor: "Aurora Lighting",
    description: "Aurora Smart Inline Relay",
    endpoints: #{ "default": 2 },

    extend: [
        on_off(#{ power_on_behavior: false }),
        electricity_meter(),
    ],
});
