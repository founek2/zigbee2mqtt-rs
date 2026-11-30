// Sunricher SR-ZG9001K2-DIM2 — Zigbee 2 button wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG9001K2-DIM2").

device(#{
    zigbee_model: ["ZGRC-KEY-007"],
    model: "SR-ZG9001K2-DIM2",
    vendor: "Sunricher",
    description: "Zigbee 2 button wall switch",
    multi_endpoint: true,

    exposes: [
        e::battery(),
        e::action(["on_1", "off_1", "stop_1", "brightness_move_up_1", "brightness_move_down_1", "brightness_stop_1", "on_2", "off_2", "stop_2", "brightness_move_up_2", "brightness_move_down_2", "brightness_stop_2"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_move(), fz::command_stop(), fz::battery()],
});
