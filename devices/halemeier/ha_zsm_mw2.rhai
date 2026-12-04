// Halemeier HA-ZSM-MW2 — S-Mitter MultiWhite2 smart remote control
// Port of the zigbee-herdsman-converters definition (src/devices/halemeier.ts, "HA-ZSM-MW2").

device(#{
    zigbee_model: ["HA-ZSM-MW2"],
    model: "HA-ZSM-MW2",
    vendor: "Halemeier",
    description: "S-Mitter MultiWhite2 smart remote control",

    exposes: [
        e::numeric("action_group", access::STATE).with_description("Group where the action was triggered on"),
        e::battery().with_access(access::STATE_GET),
        e::action(["recall_*", "on", "off", "color_temperature_step_up", "color_temperature_step_down", "brightness_step_up", "brightness_step_down"]),
    ],

    from_zigbee: [fz::battery(), fz::command_step(), fz::command_step_color_temperature(), fz::command_recall(), fz::command_off(), fz::command_on()],
    to_zigbee: [tz::battery_percentage_remaining()],
});
