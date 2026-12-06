// Sunricher SR-ZG9001K12-DIM-Z5 — 5 zone remote and dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG9001K12-DIM-Z5").

device(#{
    zigbee_model: ["ZGRC-KEY-012"],
    model: "SR-ZG9001K12-DIM-Z5",
    vendor: "Sunricher",
    description: "5 zone remote and dimmer",
    multi_endpoint: true,

    exposes: [
        e::battery(),
        e::action(["on_1", "off_1", "brightness_move_up_1", "brightness_move_down_1", "brightness_stop_1", "on_2", "off_2", "brightness_move_up_2", "brightness_move_down_2", "brightness_stop_2", "on_3", "off_3", "brightness_move_up_3", "brightness_move_down_3", "brightness_stop_3", "on_4", "off_4", "brightness_move_up_4", "brightness_move_down_4", "brightness_stop_4", "on_5", "off_5", "brightness_move_up_5", "brightness_move_down_5", "brightness_stop_5"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_move(), fz::command_stop(), fz::battery(#{ dont_divide_percentage: true })],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::bind("genOnOff", #{ endpoint: 4 }),
        zcl::bind("genOnOff", #{ endpoint: 5 }),
    ],
});
