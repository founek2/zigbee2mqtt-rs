// DIYRuZ DIYRuZ_AirSense — Air quality sensor
// Port of the zigbee-herdsman-converters definition (src/devices/diyruz.ts, "DIYRuZ_AirSense").

import "local";

device(#{
    zigbee_model: ["DIYRuZ_AirSense"],
    model: "DIYRuZ_AirSense",
    vendor: "DIYRuZ",
    description: "Air quality sensor",

    exposes: [
        e::co2(),
        e::temperature(),
        e::humidity(),
        e::pressure(),
        e::binary("led_feedback", access::ALL, "ON", "OFF").with_description("Enable LEDs feedback"),
        e::binary("enable_abc", access::ALL, "ON", "OFF").with_description("Enable ABC (Automatic Baseline Correction)"),
        e::numeric("threshold1", access::ALL).with_unit("ppm").with_description("Warning (LED2) CO2 level").with_value_min(0).with_value_max(50000),
        e::numeric("threshold2", access::ALL).with_unit("ppm").with_description("Critical (LED3) CO2 level").with_value_min(0).with_value_max(50000),
        e::numeric("temperature_offset", access::ALL).with_unit("°C").with_description("Adjust temperature").with_value_min(-20).with_value_max(20),
        e::numeric("humidity_offset", access::ALL).with_unit("%").with_description("Adjust humidity").with_value_min(-50).with_value_max(50),
        e::numeric("pressure_offset", access::ALL).with_unit("hPa").with_description("Adjust pressure").with_value_min(-1000).with_value_max(1000),
    ],

    from_zigbee: [
        fz::temperature(),
        fz::humidity(),
        fz::co2(),
        fz::pressure(),
        // fzLocal.diyruz_airsense_config_co2
        #{ cluster: "msCO2", types: ["readResponse"],
           convert: |msg, meta| {
               let d = msg.data;
               let result = #{};
               if d.ledFeedback != () { result.led_feedback = on_off(d.ledFeedback); }
               if d.enableAbc != () { result.enable_abc = on_off(d.enableAbc); }
               if d.threshold1 != () { result.threshold1 = d.threshold1; }
               if d.threshold2 != () { result.threshold2 = d.threshold2; }
               result
           } },
        // fzLocal.diyruz_airsense_config_temp
        #{ cluster: "msTemperatureMeasurement", types: ["readResponse"],
           convert: |msg, meta| if msg.data.temperatureOffset != () { #{ temperature_offset: msg.data.temperatureOffset } } else { #{} } },
        // fzLocal.diyruz_airsense_config_pres
        #{ cluster: "msPressureMeasurement", types: ["readResponse"],
           convert: |msg, meta| if msg.data.pressureOffset != () { #{ pressure_offset: msg.data.pressureOffset } } else { #{} } },
        // fzLocal.diyruz_airsense_config_hum
        #{ cluster: "msRelativeHumidity", types: ["readResponse"],
           convert: |msg, meta| if msg.data.humidityOffset != () { #{ humidity_offset: msg.data.humidityOffset } } else { #{} } },
    ],
    to_zigbee: [
        // tzLocal.diyruz_airsense_config
        #{ key: ["led_feedback", "enable_abc", "threshold1", "threshold2", "temperature_offset", "pressure_offset", "humidity_offset"],
           convert_set: |key, value, meta| switch key {
               "led_feedback" => local::write_setting("msCO2", 515, "bool", key, value, ()),
               "enable_abc" => local::write_setting("msCO2", 514, "bool", key, value, ()),
               "threshold1" => local::write_setting("msCO2", 516, "uint16", key, value, ()),
               "threshold2" => local::write_setting("msCO2", 517, "uint16", key, value, ()),
               "temperature_offset" => local::write_setting("msTemperatureMeasurement", 528, "int16", key, value, ()),
               "pressure_offset" => local::write_setting("msPressureMeasurement", 528, "int32", key, value, ()),
               "humidity_offset" => local::write_setting("msRelativeHumidity", 528, "int16", key, value, ()),
           },
           convert_get: |key, meta| [
               zcl::read("msCO2", ["ledFeedback", "enableAbc", "threshold1", "threshold2"]),
               zcl::read("msTemperatureMeasurement", ["temperatureOffset"]),
               zcl::read("msPressureMeasurement", ["pressureOffset"]),
               zcl::read("msRelativeHumidity", ["humidityOffset"]),
           ] },
    ],

    extend: [
        custom_cluster("msCO2", 1037, #{ "enableAbc": #{ id: 514, type: 16, write: true }, "ledFeedback": #{ id: 515, type: 16, write: true }, "threshold1": #{ id: 516, type: 33, write: true }, "threshold2": #{ id: 517, type: 33, write: true } }),
        custom_cluster("msTemperatureMeasurement", 1026, #{ "temperatureOffset": #{ id: 528, type: 41, write: true } }),
        custom_cluster("msPressureMeasurement", 1027, #{ "pressureOffset": #{ id: 528, type: 43, write: true } }),
        custom_cluster("msRelativeHumidity", 1029, #{ "humidityOffset": #{ id: 528, type: 41, write: true } }),
    ],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("msRelativeHumidity", #{ endpoint: 1 }),
        zcl::bind("msPressureMeasurement", #{ endpoint: 1 }),
        zcl::bind("msCO2", #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("msRelativeHumidity", "measuredValue", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("msPressureMeasurement", "measuredValue", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("msCO2", "measuredValue", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::read("msPressureMeasurement", ["scale"], #{ endpoint: 1 }),
    ],
});
