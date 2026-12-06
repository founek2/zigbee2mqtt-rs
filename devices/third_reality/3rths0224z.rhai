// Third Reality 3RTHS0224Z — Temperature and humidity sensor lite
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RTHS0224Z").

device(#{
    zigbee_model: ["3RTHS0224Z"],
    model: "3RTHS0224Z",
    vendor: "Third Reality",
    description: "Temperature and humidity sensor lite",
    ota: true,

    extend: [
        temperature(),
        humidity(),
        battery(),
        custom_cluster("3rSpecialCluster", 65281, #{ "celsiusDegreeCalibration": #{ id: 49, type: 41, manufacturer_code: 5127 }, "humidityCalibration": #{ id: 50, type: 41, manufacturer_code: 5127 }, "fahrenheitDegreeCalibration": #{ id: 51, type: 41, manufacturer_code: 5127 } }, #{ manufacturer_code: 5127 }),
    ],
});
