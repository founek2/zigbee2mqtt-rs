// EVN ZBHS4RGBW — Zigbee 4 channel RGBW remote control
// Port of the zigbee-herdsman-converters definition (src/devices/evn.ts, "ZBHS4RGBW").

device(#{
    zigbee_model: ["ZBHS4RGBW"],
    model: "ZBHS4RGBW",
    vendor: "EVN",
    description: "Zigbee 4 channel RGBW remote control",
    endpoints: #{ ep1: 1, ep2: 2, ep3: 3, ep4: 4 },
    multi_endpoint: true,

    exposes: [
        e::battery(),
        e::action(["color_move", "color_temperature_move", "brightness_step_up", "brightness_step_down", "brightness_move_up", "brightness_move_down", "brightness_stop", "hue_move", "hue_stop", "recall_*", "on", "off"]),
    ],

    from_zigbee: [fz::battery(#{ dont_divide_percentage: true }), fz::command_move_to_color(), fz::command_move_to_color_temp(), fz::command_move_hue(), fz::command_step(), fz::command_stop(), fz::command_move(), fz::command_recall(), fz::command_on(), fz::command_off()],
});
