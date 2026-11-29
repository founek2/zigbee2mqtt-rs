// SONOFF SNZB-01P — Wireless button
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

device(#{
    zigbee_model: ["SNZB-01P"],
    model: "SNZB-01P",
    vendor: "SONOFF",
    description: "Wireless button",
    ota: true,
    extend: [
        sonoff::ewelink_action(),
        battery(#{
            percentage_reporting_config: #{ min: 3600, max: 7200, change: 0 },
            voltage: true,
            voltage_reporting: true,
            voltage_reporting_config: #{ min: 3600, max: 7200, change: 0 },
        }),
    ],
});
