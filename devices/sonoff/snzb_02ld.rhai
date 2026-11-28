// SONOFF SNZB-02LD — Waterproof (IP65) sensor with screen and probe temperature detection
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

device(#{
    zigbee_model: ["SNZB-02LD"],
    model: "SNZB-02LD",
    vendor: "SONOFF",
    description: "Waterproof (IP65) sensor with screen and probe temperature detection",
    ota: true,

    extend: [
        custom_cluster("customSonoffSnzb02ld", 0xfc11, #{
            temperatureUnits: #{ id: 0x0007, type: "uint16" },
            temperatureCalibration: #{ id: 0x2003, type: "int16" },
        }),
        battery(),
        temperature(#{ reporting: #{ min: 5, max: 3600, change: 20 } }),
        bind_cluster("genPollCtrl"),
        enum_lookup(#{
            name: "temperature_units",
            lookup: [["celsius", 0], ["fahrenheit", 1]],
            cluster: "customSonoffSnzb02ld",
            attribute: "temperatureUnits",
            entity_category: "config",
            description: "The unit of the temperature displayed on the device screen. Note: wake up the device by pressing the button on the back before changing this value.",
        }),
        numeric(#{
            name: "temperature_calibration",
            cluster: "customSonoffSnzb02ld",
            attribute: "temperatureCalibration",
            entity_category: "config",
            description: "Offset to add/subtract to the reported temperature",
            value_min: -50,
            value_max: 50,
            scale: 100,
            value_step: 0.1,
            unit: "°C",
        }),
    ],
});
