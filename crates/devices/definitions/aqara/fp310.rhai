// Aqara FP310 — Presence sensor FP310
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "FP310").

import "presence";

// fp310DetectionRange: a mask of zones of 0.25 m, after the bytes [0x00, 0x03]
fn detection_range() {
    extend(#{
        exposes: [e::numeric("detection_range", access::ALL).with_value_min(0).with_value_max(6).with_value_step(0.25).with_unit("m")
            .with_description("Specifies the range that is being detected. Press the on-device button to wake the device up and refresh it's settings.")],
        from_zigbee: [#{
            cluster: "manuSpecificLumi", types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                let bytes = msg.data["410"];
                if type_of(bytes) != "array" { return (); }
                let mask = bytes.byte(2) | (bytes.byte(3) << 8) | (bytes.byte(4) << 16);
                let zones = 0;
                while mask > 0 { zones += 1; mask >>= 1; }
                #{ detection_range: zones * 0.25 }
            },
        }],
        to_zigbee: [#{
            key: ["detection_range"],
            convert_set: |key, value, meta| {
                assert_number(value);
                let distance = max(0.0, min(6.0, value.to_float()));
                let mask = (1 << math_round(distance / 0.25).to_int()) - 1;
                let bytes = buffer::from([0x00, 0x03, mask & 0xff, (mask >> 8) & 0xff, (mask >> 16) & 0xff]);
                #{ actions: [presence::write_detection_range(bytes)], state: #{ detection_range: value } }
            },
            convert_get: |key, meta| presence::read(0x019a),
        }],
    })
}

device(#{
    zigbee_model: ["lumi.sensor_occupy.acn1"],
    model: "FP310",
    vendor: "Aqara",
    description: "Presence sensor FP310",
    version: "0.0.1",
    ota: true,

    from_zigbee: [lumi::fz_specific()],

    extend: [
        lumi::manu_specific_cluster(),
        lumi::prevent_leave(),
        lumi::battery(#{ voltage_to_percentage: #{ min: 2850, max: 3000 }, voltage_attribute: 23 }),
        binary(#{ name: "presence", value_on: [true, 1], value_off: [false, 0], access: "STATE_GET", cluster: "manuSpecificLumi", attribute: #{ id: 322, type: 32 }, description: "Indicates whether the device detected presence" }),
        illuminance(),
        humidity(),
        temperature(),
        enum_lookup(#{ name: "presence_sensitivity", lookup: [["low", 1], ["medium", 2], ["high", 3]], cluster: "manuSpecificLumi", attribute: #{ id: 268, type: 32 }, description: "Presence Detection Sensitivity", manufacturer_code: 4447 }),
        numeric(#{ name: "absence_delay_timer", value_min: 10, value_max: 300, value_step: 5, scale: 1, unit: "sec", cluster: "manuSpecificLumi", attribute: #{ id: 407, type: 35 }, description: "Value for delay before the device reports absence when no presence is detected", manufacturer_code: 4447 }),
        lumi::fp1e_spatial_learning(),
        lumi::fp1e_restart_device(),
        binary(#{ name: "ai_interference_source_selfidentification", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "manuSpecificLumi", attribute: #{ id: 350, type: 32 }, description: "AI interference source self-identification switch, when enabled can identify fans, air conditioners and other interference sources", access: "ALL", manufacturer_code: 4447 }),
        binary(#{ name: "ai_sensitivity_adaptive", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "manuSpecificLumi", attribute: #{ id: 349, type: 32 }, description: "Adaptive sensitivity switch function.", access: "ALL", manufacturer_code: 4447 }),
        enum_lookup(#{ name: "temp_and_humidity_sampling", lookup: [["off", 0], ["low", 1], ["medium", 2], ["high", 3], ["custom", 4]], cluster: "manuSpecificLumi", attribute: #{ id: 368, type: 32 }, description: "Sampling time frequency, increasing affects battery life. Setting to custom allows specifying period, interval & threshold.", manufacturer_code: 4447 }),
        numeric(#{ name: "temp_and_humidity_sampling_period", value_min: 0.5, value_max: 3600, value_step: 0.5, scale: 1000, unit: "sec", cluster: "manuSpecificLumi", attribute: #{ id: 354, type: 35 }, description: "How often temp & humidity readings are taken on the device when in custom mode.", manufacturer_code: 4447 }),
        numeric(#{ name: "temp_reporting_interval", value_min: 600, value_max: 3600, value_step: 600, scale: 1000, unit: "sec", cluster: "manuSpecificLumi", attribute: #{ id: 355, type: 35 }, description: "Custom time interval for temperature data reporting.", manufacturer_code: 4447 }),
        numeric(#{ name: "temp_reporting_threshold", value_min: 0.2, value_max: 3, value_step: 0.1, scale: 100, unit: "°C", cluster: "manuSpecificLumi", attribute: #{ id: 356, type: 33 }, description: "Reporting will trigger as temperature change reaches this value when in custom mode.", manufacturer_code: 4447 }),
        enum_lookup(#{ name: "temp_reporting_mode", lookup: [["threshold", 1], ["reporting interval", 2], ["threshold and interval", 3]], cluster: "manuSpecificLumi", attribute: #{ id: 357, type: 32 }, description: "Temperature reporting type when in custom mode.", manufacturer_code: 4447 }),
        numeric(#{ name: "humidity_reporting_interval", value_min: 600, value_max: 3600, value_step: 600, scale: 1000, unit: "sec", cluster: "manuSpecificLumi", attribute: #{ id: 362, type: 35 }, description: "Custom time interval for humidity data reporting.", manufacturer_code: 4447 }),
        numeric(#{ name: "humidity_reporting_threshold", value_min: 2, value_max: 15, value_step: 0.5, scale: 100, unit: "%", cluster: "manuSpecificLumi", attribute: #{ id: 363, type: 33 }, description: "Reporting will trigger as humidity change reaches this value when in custom mode.", manufacturer_code: 4447 }),
        enum_lookup(#{ name: "humidity_report_mode", lookup: [["threshold", 1], ["reporting interval", 2], ["threshold and interval", 3]], cluster: "manuSpecificLumi", attribute: #{ id: 364, type: 32 }, description: "Humidity reporting type when in custom mode.", manufacturer_code: 4447 }),
        enum_lookup(#{ name: "light_sampling", lookup: [["off", 0], ["low", 1], ["medium", 2], ["high", 3], ["custom", 4]], cluster: "manuSpecificLumi", attribute: #{ id: 402, type: 32 }, description: "Sampling time frequency, increasing affects battery life. Setting to custom allows specifying period, interval & threshold.", manufacturer_code: 4447 }),
        numeric(#{ name: "light_sampling_period", value_min: 0.5, value_max: 3600, value_step: 0.5, scale: 1000, unit: "sec", cluster: "manuSpecificLumi", attribute: #{ id: 403, type: 35 }, description: "How often illumination readings are taken on the device when in custom mode.", manufacturer_code: 4447 }),
        numeric(#{ name: "light_reporting_interval", value_min: 20, value_max: 3600, value_step: 20, scale: 1000, unit: "sec", cluster: "manuSpecificLumi", attribute: #{ id: 404, type: 35 }, description: "Custom interval for illumination data reporting.", manufacturer_code: 4447 }),
        numeric(#{ name: "light_reporting_threshold", value_min: 3, value_max: 20, value_step: 0.5, scale: 100, unit: "%", cluster: "manuSpecificLumi", attribute: #{ id: 405, type: 33 }, description: "Reporting will trigger as illumination percentage change reaches this value when in custom mode.", manufacturer_code: 4447 }),
        enum_lookup(#{ name: "light_report_mode", lookup: [["threshold", 1], ["reporting interval", 2], ["threshold and interval", 3]], cluster: "manuSpecificLumi", attribute: #{ id: 406, type: 32 }, description: "illumination reporting type when in custom mode.", manufacturer_code: 4447 }),
        presence::track_distance(),
        numeric(#{ name: "target_distance", cluster: "manuSpecificLumi", attribute: #{ id: 351, type: 35 }, access: "STATE_GET", description: "Distance to the detected target", scale: 100, precision: 2, unit: "m" }),
        detection_range(),
        binary(#{ name: "led_disabled_night", cluster: "manuSpecificLumi", attribute: #{ id: 515, type: 16 }, value_on: [true, 1], value_off: [false, 0], description: "Enables/disables LED indicator at night", access: "ALL", entity_category: "config", manufacturer_code: 4447, reporting: false }),
        presence::led_disabled_night_time(),
        identify(),
        quirk_checkin_interval("1_HOUR"),
        lumi::zigbee_ota(),
    ],

    configure: [
        zcl::read("manuSpecificLumi", [0x00ee], #{ manufacturer_code: lumi::MANUFACTURER_CODE, endpoint: 1 }),
        zcl::read("manuSpecificLumi", [0x010c], #{ manufacturer_code: lumi::MANUFACTURER_CODE, endpoint: 1 }),
        zcl::read("manuSpecificLumi", [0x0142], #{ manufacturer_code: lumi::MANUFACTURER_CODE, endpoint: 1 }),
        zcl::read("manuSpecificLumi", [0x0197], #{ manufacturer_code: lumi::MANUFACTURER_CODE, endpoint: 1 }),
        zcl::read("manuSpecificLumi", [0x019a], #{ manufacturer_code: lumi::MANUFACTURER_CODE, endpoint: 1 }),
        zcl::bind("manuSpecificLumi", #{ endpoint: 1 }),
        zcl::report("manuSpecificLumi", [#{ attribute: #{ id: 0x0142, type: "uint8" }, min: 0, max: 3600, change: 1 }], #{ manufacturer_code: lumi::MANUFACTURER_CODE, endpoint: 1 }),
    ],
});
