// EFEKTA EFEKTA_DigiBaro — Smart digital barometer with e-ink display.
// Port of the zigbee-herdsman-converters definition (src/devices/efekta.ts, "EFEKTA_DigiBaro").

device(#{
    zigbee_model: ["EFEKTA_DigiBaro"],
    model: "EFEKTA_DigiBaro",
    vendor: "EFEKTA",
    description: "Smart digital barometer with e-ink display.",

    extend: [
        numeric(#{ name: "pressure", cluster: "msPressureMeasurement", attribute: "measuredValue", reporting: false, description: "Pressure in kPa", unit: "kPa", scale: 10, access: "STATE" }),
        numeric(#{ name: "temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: false, description: "Measured temperature value", unit: "°C", scale: 100, access: "STATE" }),
        numeric(#{ name: "humidity", cluster: "msRelativeHumidity", attribute: "measuredValue", reporting: false, description: "Measured relative humidity", unit: "%", scale: 100, access: "STATE" }),
        battery(#{ percentage_reporting_config: false, low_status: true, voltage: false, voltage_reporting: false, voltage_reporting_config: false }),
        enum_lookup(#{ name: "basic_data", lookup: [["Barometer", 0], ["T&H", 1]], cluster: "genPowerCfg", attribute: #{ id: 61445, type: 32 }, description: "Set data output on the display", access: "STATE_SET" }),
        enum_lookup(#{ name: "invert_color", lookup: [["BW", 0], ["WB", 1]], cluster: "genPowerCfg", attribute: #{ id: 61444, type: 41 }, description: "Set color mode", access: "STATE_SET" }),
        numeric(#{ name: "pressure_offset", unit: "hPa", value_min: -50, value_max: 50, value_step: 1, cluster: "msPressureMeasurement", attribute: #{ id: 528, type: 57 }, description: "Adjust pressure", access: "STATE_SET" }),
        numeric(#{ name: "temperature_offset", unit: "°C", value_min: -50, value_max: 50, value_step: 0.1, precision: 1, cluster: "msTemperatureMeasurement", attribute: #{ id: 528, type: 57 }, description: "Adjust temperature", access: "STATE_SET" }),
        numeric(#{ name: "humidity_offset", unit: "%", value_min: -50, value_max: 50, value_step: 0.1, precision: 1, cluster: "msRelativeHumidity", attribute: #{ id: 528, type: 57 }, description: "Adjust humidity", access: "STATE_SET" }),
    ],
});
