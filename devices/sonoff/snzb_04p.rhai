// SONOFF SNZB-04P — Contact sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

device(#{
    zigbee_model: ["SNZB-04P"],
    model: "SNZB-04P",
    vendor: "SONOFF",
    description: "Contact sensor",
    ota: true,
    extend: [
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1", "battery_low"] }),
        binary(#{
            name: "tamper",
            cluster: 0xfc11,
            attribute: #{ id: 0x2000, type: 0x20 },
            description: "Tamper-proof status",
            value_on: [true, 0x01],
            value_off: [false, 0x00],
            manufacturer_code: sonoff::MANUFACTURER_CODE,
            access: "STATE_GET",
        }),
        sonoff::ewelink_battery(),
    ],
});
