// ROBB ROB_200-018-0 — Zigbee knob smart dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/robb.ts, "ROB_200-018-0").

device(#{
    zigbee_model: ["ROB_200-018-0"],
    model: "ROB_200-018-0",
    vendor: "ROBB",
    description: "Zigbee knob smart dimmer",
    white_label: [
        #{ vendor: "Sunricher", model: "SR-ZG2835" },
    ],
    multi_endpoint: true,

    exposes: [
        e::battery(),
        e::action(["on_1", "off_1", "brightness_move_to_level_1", "color_temperature_move_1", "color_move_1"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_move_to_level(), fz::command_move_to_color_temp(), fz::battery(), fz::command_move_to_color()],
});
