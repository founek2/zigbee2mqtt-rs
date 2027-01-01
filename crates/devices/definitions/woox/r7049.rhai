// Woox R7049 — Smart smoke alarm
// Port of the zigbee-herdsman-converters definition (src/devices/woox.ts, "R7049").
// legacy.fz.R7049_status, legacy.tz.R7049_silenceSiren / R7049_testAlarm / R7049_alarm in Rhai.

const TEST_ALARM_RESULTS = ["checking", "check_success", "check_failure", "others"];
const BATTERY_LEVELS = ["low", "middle", "high"];

// `result[key] = lookup[value]`, called as `result.set_lookup(..)`: undefined (left out) for
// another value
fn set_lookup(key, names, value) {
    if type_of(value) == "i64" && value >= 0 && value < names.len() { this[key] = names[value]; } else { this.remove(key); }
}

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_aycxwiau" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_bxdyeaa9" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ft523twt" },
    ],
    model: "R7049",
    vendor: "Woox",
    description: "Smart smoke alarm",
    disable_default_response: true,
    // herdsman meta.timeout: requests of the generic write / command / reset wait 30 s
    timeout: 30000,

    exposes: [
        e::battery_low(),
        e::smoke().with_description("Smoke alarm status"),
        e::binary("test_alarm", access::STATE_SET, true, false).with_description("Test alarm"),
        e::enum_("test_alarm_result", access::STATE, ["checking", "check_success", "check_failure", "others"]).with_description("Test alarm result"),
        e::enum_("battery_level", access::STATE, ["low", "middle", "high"]).with_description("Battery level state"),
        e::binary("alarm", access::STATE_SET, true, false).with_description("Alarm enable"),
        e::binary("fault_alarm", access::STATE, true, false).with_description("Fault alarm status"),
        e::binary("silence_siren", access::STATE_SET, true, false).with_description("Silence siren"),
    ],

    from_zigbee: [
        #{ cluster: "manuSpecificTuya", types: ["commandDataResponse", "commandDataReport"],
           convert: |msg, meta| {
               let result = #{};
               for dp_value in msg.data.dpValues {
                   let value = tuya::dp_value(dp_value);
                   switch dp_value.dp {
                       1 => result.smoke = !js_truthy(value),
                       8 => result.test_alarm = value,
                       9 => result.set_lookup("test_alarm_result", global::TEST_ALARM_RESULTS, value),
                       11 => result.fault_alarm = js_truthy(value),
                       14 => { result.set_lookup("battery_level", global::BATTERY_LEVELS, value); result.battery_low = value == 0; }
                       16 => result.silence_siren = value,
                       20 => result.set_lookup("alarm", [true, false], value),
                   }
               }
               result
           } },
    ],
    to_zigbee: [
        #{ key: ["silence_siren"], convert_set: |key, value, meta| tuya::send_dp(16, tuya::DP_BOOL, value) },
        #{ key: ["test_alarm"], convert_set: |key, value, meta| tuya::send_dp(8, tuya::DP_BOOL, value) },
        #{ key: ["alarm"], convert_set: |key, value, meta| tuya::send_dp(20, tuya::DP_ENUM, if js_truthy(value) { 0 } else { 1 }) },
    ],
});
