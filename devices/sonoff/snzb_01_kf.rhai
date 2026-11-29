// SONOFF SNZB-01-KF — Wireless button
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

device(#{
    zigbee_model: ["KF01", "KF-01"],
    model: "SNZB-01-KF",
    vendor: "SONOFF",
    description: "Wireless button",
    extend: [sonoff::ewelink_battery()],
    exposes: [e::action(["off", "single"])],
    from_zigbee: [fz::command_status_change_notification_action()],
    to_zigbee: [],
    configure: [zcl::bind("ssIasZone", #{ endpoint: 1 })],
});
