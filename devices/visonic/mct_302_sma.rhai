// Visonic MCT-302 SMA — Magnetic door & window contact senso
// Port of the zigbee-herdsman-converters definition (src/devices/visonic.ts, "MCT-302 SMA").

device(#{
    zigbee_model: ["MCT-302 SMA"],
    model: "MCT-302 SMA",
    vendor: "Visonic",
    description: "Magnetic door & window contact senso",

    extend: [
        temperature(),
        battery(),
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
    ],
});
