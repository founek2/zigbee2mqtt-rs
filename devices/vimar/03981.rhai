// Vimar 03981 — IoT connected relay module
// Port of the zigbee-herdsman-converters definition (src/devices/vimar.ts, "03981").

device(#{
    zigbee_model: ["On_Off_Switch_Module_v1.0"],
    model: "03981",
    vendor: "Vimar",
    description: "IoT connected relay module",

    extend: [
        on_off(#{ power_on_behavior: false }),
    ],
});
