// SONOFF SNZB-04PR2 — Contact sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

device(#{
    zigbee_model: ["SNZB-04PR2"],
    model: "SNZB-04PR2",
    vendor: "SONOFF",
    description: "Contact sensor",
    version: "0.0.1",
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
        battery(#{
            percentage_reporting_config: #{ min: 3600, max: 7200, change: 2 },
            voltage: true,
            voltage_reporting: true,
            voltage_reporting_config: false,
        }),
    ],
});
