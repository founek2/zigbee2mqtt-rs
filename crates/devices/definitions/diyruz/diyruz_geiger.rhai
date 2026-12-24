// DIYRuZ DIYRuZ_Geiger — DiY Geiger counter
// Port of the zigbee-herdsman-converters definition (src/devices/diyruz.ts, "DIYRuZ_Geiger").

import "local";

device(#{
    zigbee_model: ["DIYRuZ_Geiger"],
    model: "DIYRuZ_Geiger",
    vendor: "DIYRuZ",
    description: "DiY Geiger counter",

    exposes: [
        e::action(["on", "off"]),
        e::numeric("radioactive_events_per_minute", access::STATE).with_unit("rpm").with_description("Current count radioactive pulses per minute"),
        e::numeric("radiation_dose_per_hour", access::STATE).with_unit("μR/h").with_description("Current radiation level"),
        e::binary("led_feedback", access::ALL, "ON", "OFF").with_description("Enable LED feedback"),
        e::binary("buzzer_feedback", access::ALL, "ON", "OFF").with_description("Enable buzzer feedback"),
        e::numeric("alert_threshold", access::ALL).with_unit("μR/h").with_description("Critical radiation level").with_value_min(0).with_value_max(10000),
        e::enum_("sensors_type", access::ALL, ["СБМ-20/СТС-5/BOI-33", "СБМ-19/СТС-6", "Others"]).with_description("Type of installed tubes"),
        e::numeric("sensors_count", access::ALL).with_description("Count of installed tubes").with_value_min(0).with_value_max(50),
        e::numeric("sensitivity", access::ALL).with_description("This is applicable if tubes type is set to other").with_value_min(0).with_value_max(100),
    ],

    from_zigbee: [
        // fzLocal.diyruz_geiger
        #{ cluster: "msIlluminanceMeasurement", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               // herdsman publishes both keys, undefined (left out) for an attribute the report lacks
               let result = #{};
               if msg.data.radioactiveEventsPerMinute != () { result.radioactive_events_per_minute = msg.data.radioactiveEventsPerMinute; }
               if msg.data.radiationDosePerHour != () { result.radiation_dose_per_hour = msg.data.radiationDosePerHour; }
               result
           } },
        fz::command_on(),
        fz::command_off(),
        // fzLocal.diyruz_geiger_config
        #{ cluster: "msIlluminanceLevelSensing", types: ["readResponse"],
           convert: |msg, meta| {
               let d = msg.data;
               let result = #{};
               if d.ledFeedback != () { result.led_feedback = on_off(d.ledFeedback); }
               if d.buzzerFeedback != () { result.buzzer_feedback = on_off(d.buzzerFeedback); }
               if d.sensitivity != () { result.sensitivity = d.sensitivity; }
               if d.sensorsCount != () { result.sensors_count = d.sensorsCount; }
               if d.sensorsType != () {
                   let t = local::nth(["СБМ-20/СТС-5/BOI-33", "СБМ-19/СТС-6", "Others"], d.sensorsType);
                   if t != () { result.sensors_type = t; }
               }
               if d.alertThreshold != () { result.alert_threshold = d.alertThreshold; }
               result
           } },
    ],
    to_zigbee: [
        // tzLocal.diyruz_geiger_config
        #{ key: ["sensitivity", "led_feedback", "buzzer_feedback", "sensors_count", "sensors_type", "alert_threshold"],
           convert_set: |key, value, meta| {
               let c = "msIlluminanceLevelSensing";
               switch key {
                   "sensitivity" => local::write_setting(c, 61440, "uint16", key, value, ()),
                   "led_feedback" => local::write_setting(c, 61441, "bool", key, value, ()),
                   "buzzer_feedback" => local::write_setting(c, 61442, "bool", key, value, ()),
                   "sensors_count" => local::write_setting(c, 61443, "uint8", key, value, ()),
                   "sensors_type" => local::write_setting(c, 61444, "enum8", key, value, #{ "СБМ-20/СТС-5/BOI-33": "0", "СБМ-19/СТС-6": "1", "Others": "2" }),
                   "alert_threshold" => local::write_setting(c, 61445, "uint32", key, value, ()),
               }
           },
           convert_get: |key, meta| [
               zcl::read("msIlluminanceLevelSensing", ["sensitivity", "ledFeedback", "buzzerFeedback"]),
               zcl::read("msIlluminanceLevelSensing", ["sensorsCount", "sensorsType", "alertThreshold"]),
           ] },
    ],

    extend: [
        custom_cluster("msIlluminanceLevelSensing", 1025, #{ "sensitivity": #{ id: 61440, type: 33, write: true }, "ledFeedback": #{ id: 61441, type: 16, write: true }, "buzzerFeedback": #{ id: 61442, type: 16, write: true }, "sensorsCount": #{ id: 61443, type: 32, write: true }, "sensorsType": #{ id: 61444, type: 48, write: true }, "alertThreshold": #{ id: 61445, type: 35, write: true } }),
        custom_cluster("msIlluminanceMeasurement", 1024, #{ "radioactiveEventsPerMinute": #{ id: 61441, type: 33 }, "radiationDosePerHour": #{ id: 61442, type: 35 } }),
    ],

    configure: [
        zcl::bind("msIlluminanceMeasurement", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("msIlluminanceMeasurement", [
            #{ attribute: "radioactiveEventsPerMinute", min: 0, max: 60, change: 0 },
            #{ attribute: "radiationDosePerHour", min: 0, max: 60, change: 0 },
        ], #{ endpoint: 1 }),
    ],
});
