// Paulmann 501.37 — Smart switch 4 buttons white
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "501.37").

device(#{
    zigbee_model: ["501.37"],
    model: "501.37",
    vendor: "Paulmann",
    description: "Smart switch 4 buttons white",
    multi_endpoint: true,

    exposes: [
        e::battery(),
        e::action(["on_1", "off_1", "on_2", "off_2", "brightness_move_up_1", "brightness_move_down_1", "brightness_move_stop_1", "brightness_move_up_2", "brightness_move_down_2", "brightness_move_stop_2"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::battery(), fz::command_move(), fz::command_stop()],
});
