// Wiren Board WB-MSW-ZIGBEE v.3 — Wall-mounted multi sensor
// Port of the zigbee-herdsman-converters definition (src/devices/wirenboard.ts, "WB-MSW-ZIGBEE v.3").

// a converter publishing an attribute under a name, when the message has it
fn present(cluster, attribute, name) {
    #{ cluster: cluster, types: ["readResponse", "attributeReport"],
       convert: |msg, meta| {
           let v = msg.data[attribute];
           if v == () { return (); }
           let payload = #{};
           payload[name] = v;
           payload
       } }
}

// `switchActionValues[v]`: "OFF" or "ON", nothing for another value
fn switch_action(name, v) {
    let payload = #{};
    if v == 0 || v == 1 { payload[name] = ["OFF", "ON"][v]; }
    payload
}

// `switchActionValues.indexOf(value)`
fn index_of_switch(value) { if value == "OFF" { 0 } else if value == "ON" { 1 } else { -1 } }

// a number written to an attribute, the number published
fn number_setting(key, cluster, attribute, options) {
    #{ key: [key],
       convert_set: |key, value, meta| {
           let number = to_number(value, key);
           let state = #{};
           state[key] = number;
           #{ actions: [zcl::write(cluster, [[attribute, number]], options)], state: state }
       },
       convert_get: |key, meta| [zcl::read(cluster, [attribute], options)] }
}

device(#{
    zigbee_model: ["WBMSW3"],
    model: "WB-MSW-ZIGBEE v.3",
    vendor: "Wiren Board",
    description: "Wall-mounted multi sensor",
    ota: true,
    endpoints: #{ "default": 1, l1: 2, l2: 3, l3: 4 },
    multi_endpoint: true,
    multi_endpoint_skip: ["humidity"],

    exposes: [
        e::temperature(),
        e::humidity(),
        e::occupancy(),
        e::numeric("occupancy_level", access::STATE).with_description("The measured occupancy value"),
        e::co2(),
        e::voc(),
        e::numeric("noise", access::STATE).with_unit("dBA").with_description("The measured noise value"),
        e::binary("noise_detected", access::STATE, true, false).with_description("Indicates whether the device detected noise"),
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
        e::switch_().with_endpoint("l3"),
        e::numeric("noise_timeout", access::ALL).with_unit("s").with_description("Time in seconds after which noise is cleared after detecting it (default: 60)").with_category("config").with_value_min(0).with_value_max(2000),
        e::numeric("occupancy_timeout", access::ALL).with_unit("s").with_description("Time in seconds after which occupancy is cleared after detecting it (default: 60)").with_category("config").with_value_min(0).with_value_max(2000),
        e::numeric("temperature_offset", access::SET).with_unit("°C").with_description("Self-heating compensation. The compensation value is subtracted from the measured temperature").with_category("config").with_value_min(-10).with_value_max(10),
        e::numeric("occupancy_sensitivity", access::ALL).with_description("If the sensor is triggered by the slightest movement, reduce the sensitivity, otherwise increase it (default: 50)").with_category("config").with_value_min(0).with_value_max(2000),
        e::numeric("noise_detect_level", access::ALL).with_unit("dBA").with_description("The minimum noise level at which the detector will work (default: 50)").with_category("config").with_value_min(0).with_value_max(150),
        e::enum_("co2_autocalibration", access::ALL, ["OFF", "ON"]).with_description("Automatic calibration of the CO2 sensor. If ON, the CO2 sensor will automatically calibrate every 7 days. (MH-Z19B sensor)").with_category("config"),
        e::enum_("co2_manual_calibration", access::ALL, ["OFF", "ON"]).with_description("Ventilate the room for 20 minutes, turn on manual calibration, and turn it off after one second. After about 5 minutes the CO2 sensor will show 400ppm. Calibration completed. (MH-Z19B sensor)").with_category("config"),
        e::enum_("th_heater", access::ALL, ["OFF", "ON"]).with_description("Turn on when working in conditions of high humidity (more than 70 %, RH) or condensation, if the sensor shows 0 or 100 %.").with_category("config"),
    ],

    from_zigbee: [
        // measuredValue / 100, also when missing (NaN, published as null)
        #{ cluster: "msTemperatureMeasurement", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| #{ temperature: if is_number(msg.data.measuredValue) { msg.data.measuredValue / 100.0 } else { () } } },
        fz::humidity(),
        fz::occupancy(),
        present("msOccupancySensing", "sprutOccupancyLevel", "occupancy_level"),
        fz::co2(),
        present("sprutVoc", "voc", "voc"),
        #{ cluster: "sprutNoise", types: ["readResponse", "attributeReport"],
           convert: |msg, meta| if msg.data.noise != () { #{ noise: to_fixed(msg.data.noise, 2) } } },
        #{ cluster: "sprutNoise", types: ["readResponse", "attributeReport"],
           convert: |msg, meta| if msg.data.noiseDetected != () { #{ noise_detected: msg.data.noiseDetected == 1 } } },
        fz::on_off(),
        present("msOccupancySensing", "pirOToUDelay", "occupancy_timeout"),
        present("sprutNoise", "noiseAfterDetectDelay", "noise_timeout"),
        #{ cluster: "msCO2", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               if msg.data.sprutCO2AutoCalibration != () { return switch_action("co2_autocalibration", msg.data.sprutCO2AutoCalibration); }
               if msg.data.sprutCO2Calibration != () { return switch_action("co2_manual_calibration", msg.data.sprutCO2Calibration); }
           } },
        #{ cluster: "msRelativeHumidity", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| if msg.data.sprutHeater != () { switch_action("th_heater", msg.data.sprutHeater) } },
        present("msOccupancySensing", "sprutOccupancySensitivity", "occupancy_sensitivity"),
        present("sprutNoise", "noiseDetectLevel", "noise_detect_level"),
    ],
    to_zigbee: [
        tz::on_off(),
        #{ key: ["play_store", "learn_start", "learn_stop", "clear_store", "play_ram", "learn_ram_start", "learn_ram_stop"],
           convert_set: |key, value, meta| {
               let options = #{ manufacturer_code: 26214, disable_default_response: true, disable_response: true };
               let command = switch key {
                   "play_store" => zcl::command("sprutIrBlaster", "playStore", #{ param: value.rom }, options),
                   "learn_start" => zcl::command("sprutIrBlaster", "learnStart", #{ value: value.rom }, options),
                   "learn_stop" => zcl::command("sprutIrBlaster", "learnStop", #{ value: value.rom }, options),
                   "clear_store" => zcl::command("sprutIrBlaster", "clearStore", #{}, options),
                   "play_ram" => zcl::command("sprutIrBlaster", "playRam", #{}, options),
                   "learn_ram_start" => zcl::command("sprutIrBlaster", "learnRamStart", #{}, options),
                   "learn_ram_stop" => zcl::command("sprutIrBlaster", "learnRamStop", #{}, options),
               };
               [command]
           } },
        number_setting("occupancy_timeout", "msOccupancySensing", "pirOToUDelay", #{}),
        number_setting("noise_timeout", "sprutNoise", "noiseAfterDetectDelay", #{}),
        #{ key: ["co2_autocalibration", "co2_manual_calibration"],
           convert_set: |key, value, meta| {
               assert_string(value, "co2_autocalibration/co2_manual_calibration");
               let attribute = if key == "co2_autocalibration" { "sprutCO2AutoCalibration" } else { "sprutCO2Calibration" };
               let state = #{};
               state[key] = value;
               #{ actions: [zcl::write("msCO2", [[attribute, index_of_switch(value)]], #{ manufacturer_code: 26214 })], state: state }
           },
           convert_get: |key, meta| [zcl::read("msCO2", [if key == "co2_autocalibration" { "sprutCO2AutoCalibration" } else { "sprutCO2Calibration" }], #{ manufacturer_code: 26214 })] },
        #{ key: ["th_heater"],
           convert_set: |key, value, meta| {
               assert_string(value, "th_heater");
               #{ actions: [zcl::write("msRelativeHumidity", [["sprutHeater", index_of_switch(value)]], #{ manufacturer_code: 26214 })], state: #{ th_heater: value } }
           },
           convert_get: |key, meta| [zcl::read("msRelativeHumidity", ["sprutHeater"], #{ manufacturer_code: 26214 })] },
        // the compensation is written in hundredths of a degree
        #{ key: ["temperature_offset"],
           convert_set: |key, value, meta| {
               let number = to_number(value, "temperature_offset");
               #{ actions: [zcl::write("msTemperatureMeasurement", [["sprutTemperatureOffset", number * 100.0]], #{ manufacturer_code: 26214 })], state: #{ temperature_offset: number } }
           } },
        number_setting("occupancy_sensitivity", "msOccupancySensing", "sprutOccupancySensitivity", #{ manufacturer_code: 26214 }),
        number_setting("noise_detect_level", "sprutNoise", "noiseDetectLevel", #{ manufacturer_code: 26214 }),
    ],

    extend: [
        custom_cluster("sprutVoc", 26113, #{ "voc": #{ id: 26112, type: 33, write: true, max: 65535 } }, #{ manufacturer_code: 26214 }),
        custom_cluster("sprutNoise", 26114, #{ "noise": #{ id: 26112, type: 57, write: true }, "noiseDetected": #{ id: 26113, type: 24, write: true }, "noiseDetectLevel": #{ id: 26114, type: 57, write: true }, "noiseAfterDetectDelay": #{ id: 26115, type: 33, write: true, max: 65535 } }, #{ manufacturer_code: 26214 }),
        custom_cluster("sprutIrBlaster", 26115, #{  }, #{ manufacturer_code: 26214, commands: #{ "playStore": #{ id: 0, parameters: [#{ "name": "param", "type": 32, "max": 255 }] }, "learnStart": #{ id: 1, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "learnStop": #{ id: 2, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "clearStore": #{ id: 3, parameters: [] }, "playRam": #{ id: 4, parameters: [] }, "learnRamStart": #{ id: 5, parameters: [] }, "learnRamStop": #{ id: 6, parameters: [] } } }),
        custom_cluster("msRelativeHumidity", 1029, #{ "sprutHeater": #{ id: 26112, type: 16, manufacturer_code: 26214, write: true } }),
        custom_cluster("msOccupancySensing", 1030, #{ "sprutOccupancyLevel": #{ id: 26112, type: 33, manufacturer_code: 26214, write: true, max: 65535 }, "sprutOccupancySensitivity": #{ id: 26113, type: 33, manufacturer_code: 26214, write: true, max: 65535 } }),
        custom_cluster("msTemperatureMeasurement", 1026, #{ "sprutTemperatureOffset": #{ id: 26112, type: 41, manufacturer_code: 26214, write: true, min: -32768, max: 32767 } }),
        custom_cluster("msCO2", 1037, #{ "sprutCO2Calibration": #{ id: 26112, type: 16, manufacturer_code: 26214, write: true }, "sprutCO2AutoCalibration": #{ id: 26113, type: 16, manufacturer_code: 26214, write: true } }),
        illuminance(),
    ],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("msRelativeHumidity", #{ endpoint: 1 }),
        zcl::bind("msOccupancySensing", #{ endpoint: 1 }),
        zcl::bind("msCO2", #{ endpoint: 1 }),
        zcl::bind("sprutVoc", #{ endpoint: 1 }),
        zcl::bind("sprutNoise", #{ endpoint: 1 }),
        zcl::bind("sprutIrBlaster", #{ endpoint: 1 }),
        zcl::bind("genOta", #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::report("msRelativeHumidity", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::report("msOccupancySensing", "occupancy", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("msOccupancySensing", "sprutOccupancyLevel", 10, 60, 5, #{ manufacturer_code: 26214, endpoint: 1 }),
        zcl::report("sprutNoise", "noise", 10, 60, 5, #{ endpoint: 1 }),
        zcl::read("genOnOff", ["onOff"], #{ endpoint: 2 }),
        zcl::read("genOnOff", ["onOff"], #{ endpoint: 3 }),
        zcl::read("genOnOff", ["onOff"], #{ endpoint: 4 }),
    ],
});
