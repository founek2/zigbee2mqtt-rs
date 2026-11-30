// Tuya SM0212 — Gas sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "SM0212").

device(#{
    zigbee_model: ["SM0212"],
    model: "SM0212",
    vendor: "Tuya",
    description: "Gas sensor",

    extend: [
        ias_zone_alarm(#{ zone_type: "gas", zone_attributes: ["alarm_1", "alarm_2", "tamper", "battery_low"] }),
    ],
});
