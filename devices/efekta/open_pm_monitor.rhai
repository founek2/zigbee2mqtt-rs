// EFEKTA Open_PM_Monitor — PM1, PM2.5, PM10 Monitor with retro-style analog indicator and RGB backlight
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "Open_PM_Monitor").

device(#{
    zigbee_model: ["Open_PM_Monitor"],
    model: "Open_PM_Monitor",
    vendor: "EFEKTA",
    description: "PM1, PM2.5, PM10 Monitor with retro-style analog indicator and RGB backlight",
    ota: true,

    extend: [
        identify(),
        light(#{ effect: false, power_on_behavior: false, configure_reporting: true, level_reporting_config: #{ min: 10, max: 600, change: 1 } }),
        numeric(#{ name: "pm1", unit: "µg/m³", cluster: "pm25Measurement", attribute: #{ id: 1537, type: 57 }, description: "Measured PM1.0 (particulate matter) concentration", access: "STATE", reporting: #{ min: 10, max: 600, change: 0.1 }, precision: 1 }),
        numeric(#{ name: "pm25", cluster: "pm25Measurement", attribute: "measuredValue", reporting: #{ min: 10, max: 600, change: 0.1 }, description: "Measured PM2.5 (particulate matter) concentration", unit: "µg/m³", access: "STATE", precision: 1 }),
        numeric(#{ name: "pm10", unit: "µg/m³", cluster: "pm25Measurement", attribute: #{ id: 1538, type: 57 }, description: "Measured PM10.0 (particulate matter) concentration", access: "STATE", reporting: #{ min: 10, max: 600, change: 0.1 }, precision: 1 }),
        numeric(#{ name: "aqi25", unit: "PM2.5 Index", cluster: "pm25Measurement", attribute: #{ id: 1540, type: 57 }, description: "PM 2.5 INDEX", access: "STATE", reporting: #{ min: 10, max: 600, change: 0.1 } }),
        numeric(#{ name: "tvoc", unit: "ppb", cluster: "genAnalogInput", attribute: "presentValue", description: "TVOC", access: "STATE", reporting: #{ min: 0, max: 300, change: 0 } }),
        numeric(#{ name: "eco2", unit: "ppm", cluster: "genAnalogInput", attribute: #{ id: 373, type: 57 }, description: "eCO2", access: "STATE", reporting: #{ min: 0, max: 300, change: 0 } }),
        numeric(#{ name: "aqi", unit: "index", cluster: "genAnalogInput", attribute: #{ id: 389, type: 57 }, description: "aqi", access: "STATE", reporting: #{ min: 0, max: 300, change: 0 } }),
        numeric(#{ name: "indicator_corection", value_min: -15, value_max: 15, cluster: "pm25Measurement", attribute: #{ id: 819, type: 40 }, description: "Indicator corection", access: "STATE_SET" }),
        enum_lookup(#{ name: "invert_color", lookup: [["WB", 0], ["BW", 1]], cluster: "pm25Measurement", attribute: #{ id: 61444, type: 16 }, description: "Set color mode", access: "STATE_SET" }),
    ],
});
