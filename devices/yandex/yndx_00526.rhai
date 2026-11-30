// Yandex YNDX_00526 — Contact sensor
// Port of the zigbee-herdsman-converters definition (src/devices/yandex.ts, "YNDX_00526").

device(#{
    zigbee_model: ["YNDX-00526"],
    model: "YNDX_00526",
    vendor: "Yandex",
    description: "Contact sensor",
    ota: true,

    extend: [
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1", "battery_low"] }),
        battery(#{ voltage: true }),
    ],
});
