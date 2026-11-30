// Yandex YNDX_00527 — Leak sensor
// Port of the zigbee-herdsman-converters definition (src/devices/yandex.ts, "YNDX_00527").

device(#{
    zigbee_model: ["YNDX-00527"],
    model: "YNDX_00527",
    vendor: "Yandex",
    description: "Leak sensor",
    ota: true,

    extend: [
        ias_zone_alarm(#{ zone_type: "water_leak", zone_attributes: ["alarm_1", "battery_low"] }),
        battery(#{ voltage: true }),
    ],
});
