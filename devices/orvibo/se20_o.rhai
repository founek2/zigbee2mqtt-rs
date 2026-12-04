// ORVIBO SE20-O — Smart emergency button
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "SE20-O").

device(#{
    zigbee_model: ["987b1869e4944218aa0034750d4ac585"],
    model: "SE20-O",
    vendor: "ORVIBO",
    description: "Smart emergency button",

    exposes: [
        e::action(["single"]),
    ],

    from_zigbee: [fz::command_status_change_notification_action()],
});
