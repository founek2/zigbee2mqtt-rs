// Aqara PS-S04D — Presence sensor FP300
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "PS-S04D").

import "presence";

const RANGES = 24;

// fp300BatteryPoll: firmware 0.0.0_6542 no longer sends the 0x00f7 struct with the battery
// (https://github.com/Koenkk/zigbee2mqtt/issues/32153), but still answers a read while awake. It is
// read once the last one is 4 hours old; the read waits until the device wakes up
// (quirk_checkin_interval keeps it that long).
fn battery_poll() {
    extend(#{
        poll: #{ interval: 3600, actions: [zcl::computed(|meta| {
            if date_now() - store_get(meta, "lumi_struct_last_received", 0) < 4 * 60 * 60 * 1000 { return []; }
            [zcl::optional(zcl::read("manuSpecificLumi", [0x00f7], #{ manufacturer_code: lumi::MANUFACTURER_CODE, endpoint: 1, send_policy: "queue" }))]
        })] },
        from_zigbee: [#{
            cluster: "manuSpecificLumi", types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                if msg.data["247"] != () { store_put(meta, "lumi_struct_last_received", date_now()); }
                ()
            },
        }],
    })
}

// encodeDetectionRangeComposite
fn ranges_of(value) {
    let ranges = #{};
    for i in 0..global::RANGES { ranges[`detection_range_${i}`] = ((value >> i) & 1) == 1; }
    ranges
}

// The prefix the device reported, or the default one, and the 24 zones
fn detection_range_bytes(value, meta) {
    let prefix = meta.state.detection_range_prefix;
    let bytes = buffer::alloc(5);
    bytes.write_uint_le(if is_number(prefix) { prefix } else { 0x0300 }, 0, 2);
    bytes.write_uint_le(value, 2, 3);
    bytes
}

// fp300DetectionRange
fn detection_range() {
    let composite = e::composite("detection_range_composite", "detection_range_composite", access::ALL)
        .with_description("Specifies the detection range using set of boolean settings.");
    for i in 0..global::RANGES {
        composite = composite.with_feature(e::binary(`detection_range_${i}`, access::SET, true, false)
            .with_description(`${to_fixed(i * 0.25, 2)}m - ${to_fixed((i + 1) * 0.25, 2)}m`));
    }
    extend(#{
        exposes: [
            e::numeric("detection_range", access::ALL).with_value_min(0).with_value_max((1 << 24) - 1).with_value_step(1)
                .with_description("Specifies the range that is being detected. Requires mmWave radar mode. Press the on-device button to wake the device up and refresh its' settings."),
            composite,
        ],
        from_zigbee: [#{
            cluster: "manuSpecificLumi", types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                let bytes = msg.data["410"];
                if type_of(bytes) != "array" { return (); }
                let value = if bytes.is_empty() { 0xffffff } else { bytes.read_uint_le(2, 3) };
                #{ detection_range_prefix: if bytes.is_empty() { 0x0300 } else { bytes.read_uint_le(0, 2) },
                   detection_range: value, detection_range_composite: ranges_of(value) }
            },
        }],
        to_zigbee: [
            #{ key: ["detection_range"],
               convert_set: |key, value, meta| {
                   assert_number(value);
                   let bytes = detection_range_bytes(value, meta);
                   #{ actions: [presence::write_detection_range(bytes)],
                      state: #{ detection_range: value, detection_range_composite: ranges_of(value.to_int()) } }
               },
               convert_get: |key, meta| presence::read(0x019a) },
            #{ key: ["detection_range_composite"],
               convert_set: |key, value, meta| {
                   assert_object(value);
                   let mask = 0;
                   for i in 0..global::RANGES { if js_truthy(value[`detection_range_${i}`]) { mask |= 1 << i; } }
                   #{ actions: [presence::write_detection_range(detection_range_bytes(mask, meta))],
                      state: #{ detection_range: mask, detection_range_composite: value } }
               },
               convert_get: |key, meta| presence::read(0x019a) },
        ],
    })
}

device(#{
    zigbee_model: ["lumi.sensor_occupy.agl8"],
    model: "PS-S04D",
    vendor: "Aqara",
    description: "Presence sensor FP300",
    version: "0.0.2",
    ota: true,

    exposes: [
        e::power_outage_count(false).with_description("Number of power outages (since last pairing)"),
        e::enum_("motion_sensitivity", access::ALL, ["low", "medium", "high"]).with_description("Presence Detection Sensitivity.").with_category("config"),
    ],

    from_zigbee: [lumi::fz_specific()],
    to_zigbee: [
        presence::tz_presence(),
        lumi::tz_motion_sensitivity(),
    ],

    extend: [
        lumi::manu_specific_cluster(),
        lumi::prevent_leave(),
        quirk_checkin_interval("1_HOUR"),
        lumi::battery(#{ voltage_attribute: 23, percentage_attribute: 24 }),
        battery_poll(),
        binary(#{ name: "presence", value_on: [true, 1], value_off: [false, 0], access: "STATE_GET", cluster: "manuSpecificLumi", attribute: #{ id: 322, type: 32 }, description: "Indicates whether the device detected presence" }),
        binary(#{ name: "pir_detection", value_on: [true, 1], value_off: [false, 0], access: "STATE_GET", cluster: "manuSpecificLumi", attribute: #{ id: 333, type: 32 }, description: "Indicates whether the PIR sensor detects motion (in mmWave + PIR mode after mmWave presence detection PIR sensors gets turned off so this attribute might change to false although the presence is detected)." }),
        enum_lookup(#{ name: "presence_detection_options", lookup: [["both", 0], ["mmwave", 1], ["pir", 2]], cluster: "manuSpecificLumi", attribute: #{ id: 409, type: 32 }, description: "Presence detection sensor type", manufacturer_code: 4447 }),
        binary(#{ name: "ai_interference_source_selfidentification", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "manuSpecificLumi", attribute: #{ id: 350, type: 32 }, description: "AI interference source self-identification switch, when enabled can identify fans, air conditioners and other interference sources", access: "ALL", manufacturer_code: 4447 }),
        binary(#{ name: "ai_sensitivity_adaptive", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "manuSpecificLumi", attribute: #{ id: 349, type: 32 }, description: "Adaptive sensitivity switch function.", access: "ALL", manufacturer_code: 4447 }),
        numeric(#{ name: "absence_delay_timer", value_min: 1, value_max: 300, value_step: 1, scale: 1, unit: "sec", cluster: "manuSpecificLumi", attribute: #{ id: 407, type: 35 }, description: "Value for delay before the device reports absence when no presence is detected", manufacturer_code: 4447 }),
        numeric(#{ name: "pir_detection_interval", value_min: 2, value_max: 300, value_step: 1, scale: 1, unit: "sec", cluster: "manuSpecificLumi", attribute: #{ id: 335, type: 33 }, description: "Higher detection frequency results in higher accuracy but lower battery life.", manufacturer_code: 4447 }),
        illuminance(),
        humidity(),
        temperature(),
        lumi::fp1e_spatial_learning(),
        lumi::fp1e_restart_device(),
        identify(),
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
        quirk_checkin_interval("1_HOUR"),
        lumi::zigbee_ota(),
    ],

    configure: [
        zcl::read("manuSpecificLumi", [0x00ee], #{ manufacturer_code: lumi::MANUFACTURER_CODE, endpoint: 1 }),
        zcl::read("manuSpecificLumi", [0x010c], #{ manufacturer_code: lumi::MANUFACTURER_CODE, endpoint: 1 }),
        zcl::read("manuSpecificLumi", [0x0142], #{ manufacturer_code: lumi::MANUFACTURER_CODE, endpoint: 1 }),
        zcl::read("manuSpecificLumi", [0x014f], #{ manufacturer_code: lumi::MANUFACTURER_CODE, endpoint: 1 }),
        zcl::read("manuSpecificLumi", [0x0197], #{ manufacturer_code: lumi::MANUFACTURER_CODE, endpoint: 1 }),
        zcl::read("manuSpecificLumi", [0x019a], #{ manufacturer_code: lumi::MANUFACTURER_CODE, endpoint: 1 }),
        zcl::read("manuSpecificLumi", [0x00f7], #{ manufacturer_code: lumi::MANUFACTURER_CODE, endpoint: 1 }),
        zcl::bind("manuSpecificLumi", #{ endpoint: 1 }),
        zcl::report("manuSpecificLumi", [#{ attribute: #{ id: 0x0142, type: "uint8" }, min: 0, max: 3600, change: 1 }, #{ attribute: #{ id: 0x014d, type: "uint8" }, min: 0, max: 3600, change: 1 }], #{ manufacturer_code: lumi::MANUFACTURER_CODE, endpoint: 1 }),
    ],
});
