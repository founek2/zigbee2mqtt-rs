// Sunricher SR-ZG9033TH — Zigbee temperature and humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG9033TH").

device(#{
    zigbee_model: ["ZG9032B"],
    model: "SR-ZG9033TH",
    vendor: "Sunricher",
    description: "Zigbee temperature and humidity sensor",
    multi_endpoint: true,

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2]] }),
        battery(),
        temperature(),
        numeric(#{ name: "humidity", cluster: "msRelativeHumidity", attribute: "measuredValue", reporting: #{ min: "10_SECONDS", max: "1_HOUR", change: 100 }, description: "Measured relative humidity", unit: "%", scale: 100, access: "STATE_GET", endpoint_names: ["2"] }),
        numeric(#{ name: "temperature_sensor_compensation", cluster: 1026, attribute: #{ id: 4096, type: 40 }, value_min: -5, value_max: 5, value_step: 1, unit: "°C", description: "Temperature sensor compensation (-5~+5°C)", access: "ALL", entity_category: "config", manufacturer_code: 4644, endpoint_names: ["1"] }),
        enum_lookup(#{ name: "temperature_display_unit", cluster: 1026, attribute: #{ id: 4097, type: 48 }, lookup: [["celsius", 0], ["fahrenheit", 1]], description: "Temperature display unit", access: "ALL", endpoint_name: "1", entity_category: "config", manufacturer_code: 4644 }),
        numeric(#{ name: "humidity_sensor_compensation", cluster: 1029, attribute: #{ id: 4096, type: 40 }, value_min: -5, value_max: 5, value_step: 1, unit: "%", description: "Humidity sensor compensation (-5~+5%)", access: "ALL", entity_category: "config", manufacturer_code: 4644, endpoint_names: ["2"] }),
    ],
});
