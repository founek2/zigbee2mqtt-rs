// RGB Genie ZB-5004 — Zigbee 3.0 remote control
// Port of the zigbee-herdsman-converters definition (src/devices/rgb_genie.ts, "ZB-5004").

device(#{
    zigbee_model: ["RGBgenie ZB-5004"],
    model: "ZB-5004",
    vendor: "RGB Genie",
    description: "Zigbee 3.0 remote control",

    exposes: [
        e::battery(),
        e::action(["recall_*", "on", "off", "brightness_stop", "brightness_move_up", "brightness_move_down"]),
    ],

    from_zigbee: [fz::command_recall(), fz::command_on(), fz::command_off(), fz::command_move(), fz::command_stop(), fz::battery()],
});
