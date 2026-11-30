// Aldi 141L100RC — MEGOS switch and dimming light remote control
// Port of the zigbee-herdsman-converters definition (src/devices/aldi.ts, "141L100RC").

device(#{
    fingerprint: [
        #{ model_id: "TS1001", manufacturer_name: "_TZ3000_ztrfrcsu" },
    ],
    model: "141L100RC",
    vendor: "Aldi",
    description: "MEGOS switch and dimming light remote control",

    exposes: [
        e::action(["on", "off", "brightness_stop", "brightness_step_up", "brightness_step_down", "brightness_move_up", "brightness_move_down"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_step(), fz::command_move(), fz::command_stop()],
});
