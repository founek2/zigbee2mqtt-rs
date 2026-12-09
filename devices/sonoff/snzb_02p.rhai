// SONOFF SNZB-02P — Temperature and humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

device(#{
    zigbee_model: ["SNZB-02P"],
    model: "SNZB-02P",
    vendor: "SONOFF",
    description: "Temperature and humidity sensor",
    ota: true,
    extend: [
        custom_cluster("customSonoffSnzb02p", 0xfc11, #{
            temperatureCalibration: #{ id: 0x2003, type: "int16", write: true, min: -32768 },
            humidityCalibration: #{ id: 0x2004, type: "int16", write: true, min: -32768 },
        }),
        battery(#{ percentage: true }),
        temperature(),
        humidity(),
        bind_cluster("genPollCtrl"),
        numeric(#{
            name: "temperature_calibration",
            cluster: "customSonoffSnzb02p",
            attribute: "temperatureCalibration",
            entity_category: "config",
            description: "Offset to add/subtract to the reported temperature",
            value_min: -50,
            value_max: 50,
            scale: 100,
            value_step: 0.1,
            unit: "°C",
        }),
        numeric(#{
            name: "humidity_calibration",
            cluster: "customSonoffSnzb02p",
            attribute: "humidityCalibration",
            entity_category: "config",
            description: "Offset to add/subtract to the reported relative humidity",
            value_min: -50,
            value_max: 50,
            scale: 100,
            value_step: 0.1,
            unit: "%",
        }),
    ],
});
