// Third Reality 3RTHS24BZ — Temperature and humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RTHS24BZ").

device(#{
    zigbee_model: ["3RTHS24BZ"],
    model: "3RTHS24BZ",
    vendor: "Third Reality",
    description: "Temperature and humidity sensor",
    ota: true,

    extend: [
        temperature(),
        humidity(),
        battery(),
        force_power_source("Battery"),
        custom_cluster("3rSpecialCluster", 65281, #{ "celsiusDegreeCalibration": #{ id: 49, type: 41, manufacturer_code: 4659 }, "humidityCalibration": #{ id: 50, type: 41, manufacturer_code: 4659 }, "fahrenheitDegreeCalibration": #{ id: 51, type: 41, manufacturer_code: 4659 } }, #{ manufacturer_code: 4659 }),
    ],
});
