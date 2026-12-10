// HOBEIAN ZG-303Z-z — Soil moisture sensor (pvvx/ZigbeeTLc)
// Port of the zigbee-herdsman-converters definition (src/devices/zigbeetlc.ts, "ZG-303Z-z").

device(#{
    zigbee_model: ["ZG-303Z-z"],
    model: "ZG-303Z-z",
    vendor: "HOBEIAN",
    description: "Soil moisture sensor (pvvx/ZigbeeTLc)",
    ota: true,

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2]], multi_endpoint_skip: ["humidity", "temperature", "soil_moisture"] }),
        battery(#{ voltage: true }),
        identify(),
        temperature(#{ reporting: #{ min: "10_SECONDS", max: "1_HOUR", change: 10 } }),
        without_from_zigbee(humidity(#{ reporting: #{ min: "10_SECONDS", max: "1_HOUR", change: 100 } })),
        extend(#{ from_zigbee: [#{ cluster: "msRelativeHumidity", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
                if msg.endpoint != 1 || !("measuredValue" in msg.data) {
                    return ();
                }
                #{ humidity: msg.data.measuredValue / 100.0 }
            } }] }),
        without_from_zigbee(numeric(#{ name: "soil_moisture", cluster: "msRelativeHumidity", attribute: "measuredValue", reporting: #{ min: "10_SECONDS", max: "1_HOUR", change: 100 }, description: "Measured soil moisture", unit: "%", scale: 100, access: "STATE_GET" })),
        extend(#{ from_zigbee: [#{ cluster: "msRelativeHumidity", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
                if msg.endpoint != 2 || !("measuredValue" in msg.data) {
                    return ();
                }
                #{ soil_moisture: msg.data.measuredValue / 100.0 }
            } }] }),
        numeric(#{ name: "temperature_calibration", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 256, type: 41 }, description: "Offset to add/subtract to the reported temperature (default 0°C).", unit: "°C", value_min: -50, value_max: 50, value_step: 0.01, scale: 100 }),
        numeric(#{ name: "humidity_calibration", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 257, type: 41 }, description: "Offset to add/subtract to the reported relative humidity (default 0%).", unit: "%", value_min: -50, value_max: 50, value_step: 0.01, scale: 100 }),
        numeric(#{ name: "measurement_interval", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 263, type: 32 }, description: "Configure sensor measurement interval (default 10 seconds).", unit: "s", value_min: 3, value_max: 255 }),
    ],
});
