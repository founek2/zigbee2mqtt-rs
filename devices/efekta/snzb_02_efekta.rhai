// EFEKTA SNZB-02_EFEKTA — Alternative firmware for the SONOFF SNZB-02 sensor from EfektaLab, DIY
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "SNZB-02_EFEKTA").

device(#{
    zigbee_model: ["SNZB-02_EFEKTA"],
    model: "SNZB-02_EFEKTA",
    vendor: "EFEKTA",
    description: "Alternative firmware for the SONOFF SNZB-02 sensor from EfektaLab, DIY",

    extend: [
        battery(#{ voltage: true, voltage_reporting_config: #{ min: 3600, max: 21600, change: 1 }, percentage_reporting_config: #{ min: 3600, max: 21600, change: 1 } }),
        temperature(#{ reporting: #{ min: 30, max: 1800, change: 10 } }),
        humidity(#{ reporting: #{ min: 120, max: 3600, change: 25 } }),
        numeric(#{ name: "sensor_reading_interval", unit: "sec.", value_min: 1, value_max: 60, cluster: "genPowerCfg", attribute: #{ id: 513, type: 33 }, description: "Adjust Report Delay. Setting the time in seconds, by default 6 seconds" }),
        binary(#{ name: "enabling_temperature_control", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msTemperatureMeasurement", attribute: #{ id: 544, type: 16 }, description: "Enables/disables Tempearure control", access: "STATE_SET" }),
        enum_lookup(#{ name: "temperature_actions", lookup: [["HEAT", 0], ["COOL", 1]], cluster: "msTemperatureMeasurement", attribute: #{ id: 549, type: 16 }, description: "Heat or cool", access: "STATE_SET" }),
        numeric(#{ name: "high_temperature", unit: "°C", value_min: -40, value_max: 90, cluster: "msTemperatureMeasurement", attribute: #{ id: 545, type: 41 }, description: "Setting High Temperature Border", access: "STATE_SET" }),
        numeric(#{ name: "low_temperature", unit: "°C", value_min: -40, value_max: 90, cluster: "msTemperatureMeasurement", attribute: #{ id: 546, type: 41 }, description: "Setting Low Temperature Border", access: "STATE_SET" }),
        binary(#{ name: "enabling_humidity_control", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msRelativeHumidity", attribute: #{ id: 544, type: 16 }, description: "Enables/disables Humidity control", access: "STATE_SET" }),
        enum_lookup(#{ name: "humidity_actions", lookup: [["WET", 0], ["DRY", 1]], cluster: "msRelativeHumidity", attribute: #{ id: 549, type: 16 }, description: "Wet or dry", access: "STATE_SET" }),
        numeric(#{ name: "high_humidity", unit: "%", value_min: 0, value_max: 99, cluster: "msRelativeHumidity", attribute: #{ id: 545, type: 33 }, description: "Setting High Humidity Border", access: "STATE_SET" }),
        numeric(#{ name: "low_humidity", unit: "%", value_min: 0, value_max: 99, cluster: "msRelativeHumidity", attribute: #{ id: 546, type: 33 }, description: "Setting Low Humidity Border", access: "STATE_SET" }),
    ],
});
