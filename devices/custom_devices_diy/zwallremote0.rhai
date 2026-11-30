// Custom devices (DiY) ZWallRemote0 — Matts Wall Switch Remote
// Port of the zigbee-herdsman-converters definition (src/devices/custom_devices_diy.ts, "ZWallRemote0").

device(#{
    zigbee_model: ["ZWallRemote0"],
    model: "ZWallRemote0",
    vendor: "Custom devices (DiY)",
    description: "Matts Wall Switch Remote",

    exposes: [
        e::action(["toggle"]),
    ],

    from_zigbee: [fz::command_toggle()],
});
