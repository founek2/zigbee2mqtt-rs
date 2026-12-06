// EcoDim ED-10012 — Zigbee 4 button wall switch - white
// Port of the zigbee-herdsman-converters definition (src/devices/ecodim.ts, "ED-10012").

device(#{
    zigbee_model: ["ED-10012"],
    model: "ED-10012",
    vendor: "EcoDim",
    description: "Zigbee 4 button wall switch - white",
    multi_endpoint: true,

    exposes: [
        e::battery(),
        e::action(["on_1", "off_1", "brightness_move_up_1", "brightness_move_down_1", "brightness_stop_1", "on_2", "off_2", "brightness_move_up_2", "brightness_move_down_2", "brightness_stop_2"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_move(), fz::command_stop(), fz::battery(#{ dont_divide_percentage: true })],
});
