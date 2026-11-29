// SONOFF MG1_5RZ — Zigbee human presence radar (5.8 GHz)
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

device(#{
    zigbee_model: ["MG1_5RZ"],
    model: "MG1_5RZ",
    vendor: "SONOFF",
    description: "Zigbee human presence radar (5.8 GHz)",
    extend: [
        occupancy(#{ reporting: false }),
        numeric(#{
            name: "occupied_to_unoccupied_delay",
            cluster: "msOccupancySensing",
            attribute: "ultrasonicOToUDelay",
            description: "Ultrasonic occupied → unoccupied delay (seconds)",
            value_min: 60,
            value_max: 65535,
        }),
        numeric(#{
            name: "unoccupied_to_occupied_delay",
            cluster: "msOccupancySensing",
            attribute: "ultrasonicUToODelay",
            description: "Ultrasonic unoccupied → occupied delay (seconds)",
            value_min: 0,
            value_max: 65535,
        }),
        enum_lookup(#{
            name: "occupancy_sensitivity",
            lookup: [["low", 1], ["medium", 2], ["high", 3]],
            cluster: "msOccupancySensing",
            attribute: "ultrasonicUToOThreshold",
            description: "Sensitivity of human presence detection",
        }),
    ],
});
