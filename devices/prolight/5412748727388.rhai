// Prolight 5412748727388 — Remote control
// Port of the zigbee-herdsman-converters definition (src/devices/prolight.ts, "5412748727388").

device(#{
    zigbee_model: ["PROLIGHT REMOTE CONTROL"],
    model: "5412748727388",
    vendor: "Prolight",
    description: "Remote control",

    exposes: [
        e::battery(),
        e::action(["on", "off", "color_temperature_move", "color_temperature_move_up", "color_temperature_move_down", "color_move", "brightness_move_up", "brightness_move_down", "brightness_stop", "brightness_move_to_level"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_move_to_level(), fz::command_move(), fz::command_stop(), fz::command_move_to_color_temp(), fz::command_move_to_color(), fz::command_move_color_temperature(), fz::battery()],
});
