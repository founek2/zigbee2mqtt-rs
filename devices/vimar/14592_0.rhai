// Vimar 14592.0 — 2-way switch IoT connected mechanism
// Port of the zigbee-herdsman-converters definition (src/devices/vimar.ts, "14592.0").

device(#{
    zigbee_model: ["2_Way_Switch_v1.0", "On_Off_Switch_v1.0"],
    model: "14592.0",
    vendor: "Vimar",
    description: "2-way switch IoT connected mechanism",

    extend: [
        on_off(#{ power_on_behavior: false }),
    ],
});
