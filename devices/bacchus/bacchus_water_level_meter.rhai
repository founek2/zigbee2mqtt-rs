// Bacchus Bacchus Water level meter — Bacchus tank water level sensor
// Port of the zigbee-herdsman-converters definition (src/devices/bacchus.ts, "Bacchus Water level meter").

device(#{
    zigbee_model: ["Bacchus Water level meter"],
    model: "Bacchus Water level meter",
    vendor: "Bacchus",
    description: "Bacchus tank water level sensor",

    extend: [
        numeric(#{ name: "water_level", unit: "cm", scale: 10, cluster: "genAnalogInput", attribute: "presentValue", description: "Current water level in cm", access: "STATE", reporting: #{ min: 0, max: 3600, change: 0 } }),
        binary(#{ name: "out_of_service", value_on: ["True", 1], value_off: ["False", 0], cluster: "genAnalogInput", attribute: "outOfService", description: "Level is out if service", access: "STATE", reporting: #{ min: 0, max: 3600, change: 0 } }),
        numeric(#{ name: "filling", unit: "%", cluster: "genAnalogInput", attribute: #{ id: 61446, type: 57 }, description: "Tank filling", access: "STATE" }),
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: #{ min: 0, max: 3600, change: 0 }, description: "Measured temperature value", unit: "°C", scale: 100, access: "STATE" }),
        numeric(#{ name: "tank_height", unit: "cm", value_min: 0, value_max: 450, scale: 10, cluster: "genAnalogInput", attribute: #{ id: 61445, type: 57 }, description: "Water tank height in cm", access: "STATE_SET" }),
        numeric(#{ name: "alarm_min_threshold", unit: "%", value_min: 0, value_max: 100, cluster: "genAnalogInput", attribute: "minPresentValue", description: "Min threshold for alarm binding", access: "STATE_SET" }),
        numeric(#{ name: "alarm_max_threshold", unit: "%", value_min: 0, value_max: 100, cluster: "genAnalogInput", attribute: "maxPresentValue", description: "Max threshold for alarm binding", access: "STATE_SET" }),
        binary(#{ name: "invert_threshold", value_on: ["True", 1], value_off: ["False", 0], cluster: "genOnOff", attribute: #{ id: 61448, type: 16 }, description: "Invert thresholds for on and off commands", access: "STATE_SET" }),
        numeric(#{ name: "measurment_period", unit: "min", value_min: 0, value_max: 3600, cluster: "genAnalogInput", attribute: #{ id: 61447, type: 33 }, description: "Max threshold for alarm binding", access: "STATE_SET" }),
        battery(#{ voltage: true, voltage_reporting_config: #{ min: 0, max: 3600, change: 0 }, percentage_reporting_config: #{ min: 0, max: 3600, change: 0 } }),
    ],

    configure: [
        zcl::read("genAnalogInput", [0xf005, 0xf007, "minPresentValue", "maxPresentValue", "outOfService"], #{ endpoint: 1 }),
        zcl::read("genOnOff", [0xf008], #{ endpoint: 1 }),
    ],
});
