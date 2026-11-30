// Swann SWO-WDS1PA — Window/door sensor
// Port of the zigbee-herdsman-converters definition (src/devices/swann.ts, "SWO-WDS1PA").

device(#{
    zigbee_model: ["SWO-WDS1PA"],
    model: "SWO-WDS1PA",
    vendor: "Swann",
    description: "Window/door sensor",

    exposes: [
        e::contact(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1()],
});
