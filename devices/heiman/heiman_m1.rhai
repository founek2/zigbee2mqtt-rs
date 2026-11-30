// Heiman Heiman-M1 — Door sensor
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "Heiman-M1").

device(#{
    zigbee_model: ["DOOR_TPV13", "DOOR_TPV12"],
    model: "Heiman-M1",
    vendor: "Heiman",
    description: "Door sensor",

    exposes: [
        e::contact(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1()],
});
