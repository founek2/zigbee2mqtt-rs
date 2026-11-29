// SONOFF SNZB-03P — Zigbee PIR sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

device(#{
    zigbee_model: ["SNZB-03P"],
    model: "SNZB-03P",
    vendor: "SONOFF",
    description: "Zigbee PIR sensor",
    ota: true,
    extend: [
        occupancy(),
        numeric(#{
            name: "motion_timeout",
            cluster: "msOccupancySensing",
            attribute: "ultrasonicOToUDelay",
            description: "Occupied to unoccupied delay",
            value_min: 5,
            value_max: 60,
        }),
        enum_lookup(#{
            name: "illumination",
            lookup: [["dim", 0], ["bright", 1]],
            cluster: 0xfc11,
            attribute: #{ id: 0x2001, type: 0x20 },
            manufacturer_code: sonoff::MANUFACTURER_CODE,
            description: "Only updated when occupancy is detected",
            access: "STATE",
        }),
        sonoff::ewelink_battery(),
    ],
});
