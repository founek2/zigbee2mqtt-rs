// EcoDim ED-10014 — Zigbee 8 button wall switch - white
// Port of the zigbee-herdsman-converters definition (src/devices/ecodim.ts, "ED-10014").

device(#{
    zigbee_model: ["ED-10014"],
    model: "ED-10014",
    vendor: "EcoDim",
    description: "Zigbee 8 button wall switch - white",
    multi_endpoint: true,

    exposes: [
        e::battery(),
        e::action(["on_1", "off_1", "brightness_move_up_1", "brightness_move_down_1", "brightness_stop_1", "on_2", "off_2", "brightness_move_up_2", "brightness_move_down_2", "brightness_stop_2", "on_3", "off_3", "brightness_move_up_3", "brightness_move_down_3", "brightness_stop_3", "on_4", "off_4", "brightness_move_up_4", "brightness_move_down_4", "brightness_stop_4"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_move(), fz::command_stop(), fz::battery()],
});
