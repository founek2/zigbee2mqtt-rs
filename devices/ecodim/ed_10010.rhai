// EcoDim ED-10010 — Zigbee 2 button wall switch - white
// Port of the zigbee-herdsman-converters definition (src/devices/ecodim.ts, "ED-10010").

device(#{
    zigbee_model: ["ED-10010"],
    model: "ED-10010",
    vendor: "EcoDim",
    description: "Zigbee 2 button wall switch - white",
    multi_endpoint: true,

    exposes: [
        e::battery(),
        e::action(["on", "off", "brightness_move_up", "brightness_move_down", "brightness_stop"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_move(), fz::command_stop(), fz::battery()],
});
