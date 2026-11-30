// EcoDim ED-10011 — Zigbee 2 button wall switch - black
// Port of the zigbee-herdsman-converters definition (src/devices/ecodim.ts, "ED-10011").

device(#{
    zigbee_model: ["ED-10011"],
    model: "ED-10011",
    vendor: "EcoDim",
    description: "Zigbee 2 button wall switch - black",

    exposes: [
        e::battery(),
        e::action(["on_1", "off_1", "brightness_move_up_1", "brightness_move_down_1", "brightness_stop_1"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_move(), fz::command_stop(), fz::battery()],
});
