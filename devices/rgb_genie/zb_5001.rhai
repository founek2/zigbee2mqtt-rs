// RGB Genie ZB-5001 — Zigbee 3.0 remote control
// Port of the zigbee-herdsman-converters definition (src/devices/rgb_genie.ts, "ZB-5001").

device(#{
    zigbee_model: ["RGBgenie ZB-5001"],
    model: "ZB-5001",
    vendor: "RGB Genie",
    description: "Zigbee 3.0 remote control",

    exposes: [
        e::battery(),
        e::action(["recall_*", "on", "off", "brightness_stop", "brightness_move_up", "brightness_move_down"]),
    ],

    from_zigbee: [fz::command_recall(), #{ cluster: "genOnOff", types: ["commandOn"],
           convert: |msg, meta| {
               let payload = #{ action: postfix_with_endpoint_name("on", msg, meta) };
               add_action_group(payload, msg);
               payload
           } }, #{ cluster: "genOnOff", types: ["commandOff"],
           convert: |msg, meta| {
               let payload = #{ action: postfix_with_endpoint_name("off", msg, meta) };
               add_action_group(payload, msg);
               payload
           } }, fz::command_move(), fz::command_stop(), fz::battery()],
});
