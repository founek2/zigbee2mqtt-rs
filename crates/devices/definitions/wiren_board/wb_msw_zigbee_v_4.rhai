// Wiren Board WB-MSW-ZIGBEE v.4 — Wall-mounted multi sensor
// Port of the zigbee-herdsman-converters definition (src/devices/wirenboard.ts, "WB-MSW-ZIGBEE v.4").

device(#{
    zigbee_model: ["WBMSW4"],
    model: "WB-MSW-ZIGBEE v.4",
    vendor: "Wiren Board",
    description: "Wall-mounted multi sensor",
    ota: true,

    extend: [
        custom_cluster("sprutVoc", 26113, #{ "voc": #{ id: 26112, type: 33, write: true, max: 65535 } }, #{ manufacturer_code: 26214 }),
        custom_cluster("sprutNoise", 26114, #{ "noise": #{ id: 26112, type: 57, write: true }, "noiseDetected": #{ id: 26113, type: 24, write: true }, "noiseDetectLevel": #{ id: 26114, type: 57, write: true }, "noiseAfterDetectDelay": #{ id: 26115, type: 33, write: true, max: 65535 } }, #{ manufacturer_code: 26214 }),
        custom_cluster("sprutIrBlaster", 26115, #{  }, #{ manufacturer_code: 26214, commands: #{ "playStore": #{ id: 0, parameters: [#{ "name": "param", "type": 32, "max": 255 }] }, "learnStart": #{ id: 1, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "learnStop": #{ id: 2, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "clearStore": #{ id: 3, parameters: [] }, "playRam": #{ id: 4, parameters: [] }, "learnRamStart": #{ id: 5, parameters: [] }, "learnRamStop": #{ id: 6, parameters: [] } } }),
        custom_cluster("msRelativeHumidity", 1029, #{ "sprutHeater": #{ id: 26112, type: 16, manufacturer_code: 26214, write: true } }),
        custom_cluster("msOccupancySensing", 1030, #{ "sprutOccupancyLevel": #{ id: 26112, type: 33, manufacturer_code: 26214, write: true, max: 65535 }, "sprutOccupancySensitivity": #{ id: 26113, type: 33, manufacturer_code: 26214, write: true, max: 65535 } }),
        custom_cluster("msTemperatureMeasurement", 1026, #{ "sprutTemperatureOffset": #{ id: 26112, type: 41, manufacturer_code: 26214, write: true, min: -32768, max: 32767 } }),
        custom_cluster("msCO2", 1037, #{ "sprutCO2Calibration": #{ id: 26112, type: 16, manufacturer_code: 26214, write: true }, "sprutCO2AutoCalibration": #{ id: 26113, type: 16, manufacturer_code: 26214, write: true } }),
        custom_cluster("genBasic", 0, #{ "deviceVersion": #{ id: 26113, type: 66, manufacturer_code: 26214, write: true }, "deviceSignature": #{ id: 26114, type: 66, manufacturer_code: 26214, write: true }, "deviceBootVersion": #{ id: 26115, type: 66, manufacturer_code: 26214, write: true }, "componentVersion": #{ id: 26117, type: 66, manufacturer_code: 26214, write: true }, "componentSignature": #{ id: 26118, type: 66, manufacturer_code: 26214, write: true } }),
        custom_cluster("sprutDevice", 26112, #{ "isConnected": #{ id: 26116, type: 16, write: true }, "UartBaudRate": #{ id: 26113, type: 35, write: true, max: 4294967295 } }, #{ manufacturer_code: 26214, commands: #{ "debug": #{ id: 103, parameters: [#{ "name": "data", "type": 32, "max": 255 }] } } }),
        device_endpoints(#{ endpoints: [["default", 1], ["l1", 2], ["l2", 3], ["l3", 4], ["indicator", 5]], multi_endpoint_skip: ["occupancy"] }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["l1", "l2", "l3"] }),
        binary(#{ name: "activity_led", cluster: "genBinaryOutput", attribute: "presentValue", description: "Controls green activity LED", reporting: #{ min: "MIN", max: "MAX", change: 1 }, value_on: [true, 1], value_off: [false, 0], access: "ALL", entity_category: "config", endpoint_name: "indicator" }),
        binary(#{ name: "uart_connection", cluster: "sprutDevice", attribute: "isConnected", value_on: [true, 1], value_off: [false, 0], description: "Indicates whether the device is communicating with sensors via UART", access: "STATE_GET", entity_category: "diagnostic" }),
        temperature(),
        numeric(#{ name: "temperature_offset", cluster: "msTemperatureMeasurement", attribute: "sprutTemperatureOffset", description: "Self-heating compensation. The compensation value is subtracted from the measured temperature (default: 0)", value_min: -10, value_max: 10, unit: "°C", scale: 100, access: "ALL", entity_category: "config", manufacturer_code: 26214 }),
        humidity(),
        binary(#{ name: "th_heater", cluster: "msRelativeHumidity", attribute: "sprutHeater", description: "Turn on when working in conditions of high humidity (more than 70 %, RH) or condensation, if the sensor shows 0 or 100 %.", value_on: [true, 1], value_off: [false, 0], access: "ALL", entity_category: "config", manufacturer_code: 26214 }),
        numeric(#{ name: "co2", cluster: "msCO2", label: "CO2", attribute: "measuredValue", reporting: #{ min: "10_SECONDS", max: "1_HOUR", change: 5e-05 }, description: "Measured value", unit: "ppm", scale: 1e-06, access: "STATE_GET" }),
        illuminance(),
        occupancy(),
        numeric(#{ name: "occupancy_sensitivity", cluster: "msOccupancySensing", attribute: "sprutOccupancySensitivity", description: "If the sensor is triggered by the slightest movement, reduce the sensitivity, otherwise increase it (default: 50)", value_min: 0, value_max: 2000, access: "ALL", entity_category: "config", manufacturer_code: 26214 }),
        numeric(#{ name: "occupancy_level", cluster: "msOccupancySensing", attribute: "sprutOccupancyLevel", reporting: #{ min: "10_SECONDS", max: "1_MINUTE", change: 5 }, description: "Measured occupancy level", access: "STATE_GET", entity_category: "diagnostic" }),
        numeric(#{ name: "occupancy_timeout", cluster: "msOccupancySensing", attribute: "pirOToUDelay", description: "Time in seconds after which occupancy is cleared after detecting it (default: 60)", value_min: 0, value_max: 2000, unit: "s", access: "ALL", entity_category: "config" }),
        numeric(#{ name: "noise", cluster: "sprutNoise", attribute: "noise", reporting: #{ min: "10_SECONDS", max: "1_MINUTE", change: 5 }, description: "Measured noise level", unit: "dBA", precision: 2, access: "STATE_GET", entity_category: "diagnostic" }),
        numeric(#{ name: "noise_detect_level", cluster: "sprutNoise", attribute: "noiseDetectLevel", description: "The minimum noise level at which the detector will work (default: 50)", value_min: 0, value_max: 150, unit: "dBA", access: "ALL", entity_category: "config", manufacturer_code: 26214 }),
        binary(#{ name: "noise_detected", cluster: "sprutNoise", attribute: "noiseDetected", value_on: [true, 1], value_off: [false, 0], description: "Indicates whether the device detected noise", access: "STATE_GET" }),
        numeric(#{ name: "noise_timeout", cluster: "sprutNoise", attribute: "noiseAfterDetectDelay", description: "Time in seconds after which noise is cleared after detecting it (default: 60)", value_min: 0, value_max: 2000, unit: "s", access: "ALL", entity_category: "config" }),
        numeric(#{ name: "voc", label: "VOC", cluster: "sprutVoc", attribute: "voc", reporting: #{ min: "10_SECONDS", max: "1_MINUTE", change: 10 }, description: "Measured VOC level", unit: "µg/m³", access: "STATE_GET" }),
        // sprutIrBlaster(): the IR blaster commands, not answered
        extend(#{
            to_zigbee: [#{ key: ["play_store", "learn_start", "learn_stop", "clear_store", "play_ram", "learn_ram_start", "learn_ram_stop"],
                convert_set: |key, value, meta| {
                    let options = #{ manufacturer_code: 26214, disable_default_response: true, disable_response: true };
                    let command = |name, payload| [zcl::command("sprutIrBlaster", name, payload, options)];
                    switch key {
                        "play_store" => command.call("playStore", #{ param: value.rom }),
                        "learn_start" => command.call("learnStart", #{ value: value.rom }),
                        "learn_stop" => command.call("learnStop", #{ value: value.rom }),
                        "clear_store" => command.call("clearStore", #{}),
                        "play_ram" => command.call("playRam", #{}),
                        "learn_ram_start" => command.call("learnRamStart", #{}),
                        "learn_ram_stop" => command.call("learnRamStop", #{}),
                    }
                } }],
            configure: [zcl::setup_binding("sprutIrBlaster")],
        }),
        enum_lookup(#{ name: "uart_baud_rate", lookup: [["9600", 9600], ["19200", 19200], ["38400", 38400], ["57600", 57600], ["115200", 115200]], cluster: "sprutDevice", attribute: "UartBaudRate", description: "UART baud rate", access: "ALL", entity_category: "config" }),
    ],
});
