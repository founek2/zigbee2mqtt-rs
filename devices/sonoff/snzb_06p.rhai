// SONOFF SNZB-06P — Zigbee occupancy sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

device(#{
    zigbee_model: ["SNZB-06P"],
    model: "SNZB-06P",
    vendor: "SONOFF",
    description: "Zigbee occupancy sensor",
    ota: true,
    extend: [
        occupancy(#{ reporting: false }),
        numeric(#{
            name: "occupancy_timeout",
            cluster: "msOccupancySensing",
            attribute: "ultrasonicOToUDelay",
            description: "Occupied to unoccupied delay",
            value_min: 15,
            value_max: 65535,
        }),
        enum_lookup(#{
            name: "occupancy_sensitivity",
            lookup: [["low", 1], ["medium", 2], ["high", 3]],
            cluster: "msOccupancySensing",
            attribute: "ultrasonicUToOThreshold",
            description: "Sensitivity of human presence detection",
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
    ],
});
