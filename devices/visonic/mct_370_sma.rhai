// Visonic MCT-370 SMA — Magnetic door & window contact sensor
// Port of the zigbee-herdsman-converters definition (src/devices/visonic.ts, "MCT-370 SMA").

device(#{
    zigbee_model: ["MCT-370 SMA"],
    model: "MCT-370 SMA",
    vendor: "Visonic",
    description: "Magnetic door & window contact sensor",

    exposes: [
        e::contact(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1()],
});
