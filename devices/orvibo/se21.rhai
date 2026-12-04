// ORVIBO SE21 — Smart emergency button
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "SE21").

device(#{
    zigbee_model: ["72bd56c539ca4c7fba73a9be0ae0d19f"],
    model: "SE21",
    vendor: "ORVIBO",
    description: "Smart emergency button",

    exposes: [
        e::action(["off", "single", "double", "hold"]),
    ],

    from_zigbee: [fz::command_status_change_notification_action()],
});
