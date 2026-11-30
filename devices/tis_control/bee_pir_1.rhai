// TIS Control BEE PIR 1 — PIR Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tis_control.ts, "BEE PIR 1").

device(#{
    zigbee_model: ["ED6XX"],
    model: "BEE PIR 1",
    vendor: "TIS Control",
    description: "PIR Sensor",

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
    ],
});
