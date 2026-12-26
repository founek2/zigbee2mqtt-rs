// StuckAtPrototype AirCube — AirCube air quality monitor
// Port of the zigbee-herdsman-converters definition (src/devices/stuckatprototype.ts, "AirCube").
// The CO2 and illuminance sensors are optional: shown and configured only when the device has
// their cluster (`whenClusterPresent`).

device(#{
    zigbee_model: ["AirCube"],
    model: "AirCube",
    vendor: "StuckAtPrototype",
    description: "AirCube air quality monitor",

    extend: [
        custom_cluster("aircubeAirQuality", 64513, #{ "eco2": #{ id: 0, type: 33 }, "etvoc": #{ id: 1, type: 33 }, "aqi": #{ id: 2, type: 33 } }),
        temperature(#{ reporting: #{ min: "10_SECONDS", max: "1_MINUTE", change: 50 } }),
        humidity(#{ reporting: #{ min: "10_SECONDS", max: "1_MINUTE", change: 100 } }),
        numeric(#{ name: "eco2", cluster: "aircubeAirQuality", attribute: #{ id: 0, type: 33 }, label: "Equivalent CO2", description: "Equivalent CO2 estimated from VOC (ENS16x)", unit: "ppm", access: "STATE_GET", value_min: 400, value_max: 8192, reporting: #{ min: "10_SECONDS", max: "1_MINUTE", change: 50 } }),
        numeric(#{ name: "voc", cluster: "aircubeAirQuality", attribute: #{ id: 1, type: 33 }, label: "VOC parts", description: "Equivalent total VOC (tVOC)", unit: "ppb", access: "STATE_GET", value_min: 0, value_max: 65535, reporting: #{ min: "10_SECONDS", max: "1_MINUTE", change: 10 } }),
        numeric(#{ name: "aqi", cluster: "aircubeAirQuality", attribute: #{ id: 2, type: 33 }, label: "VOC level", description: "TVOC-derived VOC level (0-500)", access: "STATE_GET", value_min: 0, value_max: 500, reporting: #{ min: "10_SECONDS", max: "1_MINUTE", change: 5 } }),
        numeric(#{ name: "brightness", cluster: "genAnalogOutput", attribute: "presentValue", label: "Brightness", description: "LED brightness", unit: "%", access: "ALL", value_min: 0, value_max: 100, value_step: 1, precision: 0, reporting: #{ min: "10_SECONDS", max: "1_MINUTE", change: 5 } }),
                when_cluster_present(numeric(#{ name: "co2", cluster: "msCO2", label: "CO2", attribute: "measuredValue", reporting: #{ min: "10_SECONDS", max: "1_HOUR", change: 5e-05 }, description: "Measured value", unit: "ppm", scale: 1e-06, access: "STATE_GET" }), "msCO2"),
                when_cluster_present(illuminance(), "msIlluminanceMeasurement"),
        identify(),
    ],
});
