// Bacchus Duck Pool Thermometer — Bacchus Duck pool thermomemeter
// Port of the zigbee-herdsman-converters definition (src/devices/bacchus.ts, "Duck Pool Thermometer").

device(#{
    zigbee_model: ["Duck Pool Thermometer"],
    model: "Duck Pool Thermometer",
    vendor: "Bacchus",
    description: "Bacchus Duck pool thermomemeter",

    extend: [
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: #{ min: 0, max: 3600, change: 0 }, description: "Measured temperature value", unit: "°C", scale: 100, access: "STATE" }),
        numeric(#{ name: "measurment_period", unit: "sec", value_min: 0, value_max: 3600, cluster: "msTemperatureMeasurement", attribute: #{ id: 61442, type: 33 }, description: "Temperature measurement period", access: "STATE_SET" }),
        numeric(#{ name: "threshold", unit: "°C", value_min: 0, value_max: 30, cluster: "msTemperatureMeasurement", attribute: #{ id: 61441, type: 33 }, description: "Min threshold for alarm binding", access: "STATE_SET" }),
        battery(#{ voltage: true, voltage_reporting_config: #{ min: 0, max: 3600, change: 0 }, percentage_reporting_config: #{ min: 0, max: 3600, change: 0 } }),
    ],

    configure: [
        zcl::read("msTemperatureMeasurement", [0xf001, 0xf002], #{ endpoint: 1 }),
        zcl::read("genAnalogInput", [0xf005, 0xf007, "minPresentValue", "maxPresentValue"], #{ endpoint: 1 }),
    ],
});
