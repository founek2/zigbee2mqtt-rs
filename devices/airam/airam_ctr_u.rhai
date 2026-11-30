// Airam AIRAM-CTR.U — CTR.U remote
// Port of the zigbee-herdsman-converters definition (src/devices/airam.ts, "AIRAM-CTR.U").

device(#{
    zigbee_model: ["ZBT-Remote-EU-DIMV1A2"],
    model: "AIRAM-CTR.U",
    vendor: "Airam",
    description: "CTR.U remote",

    exposes: [
        e::action(["on", "off", "brightness_down_click", "brightness_up_click", "brightness_down_hold", "brightness_up_hold", "brightness_down_release", "brightness_up_release"]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz::command_step(), fz::command_move(), fz::command_stop(), fz::command_recall()],
});
