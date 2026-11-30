// Vimar RemoteControl_v1.0 — Remote control IoT
// Port of the zigbee-herdsman-converters definition (src/devices/vimar.ts, "RemoteControl_v1.0").

device(#{
    zigbee_model: ["RemoteControl_v1.0"],
    model: "RemoteControl_v1.0",
    vendor: "Vimar",
    description: "Remote control IoT",

    extend: [
        commands_on_off(),
        commands_window_covering(),
        commands_level_ctrl(),
    ],
});
