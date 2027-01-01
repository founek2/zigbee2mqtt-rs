// Tuya SA12IZL — Smart smoke alarm
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "SA12IZL").
// legacy.fz.SA12IZL, legacy.tz.SA12IZL_silence_siren / SA12IZL_alarm in Rhai: every datapoint of a message.

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_5d3vhjro" },
    ],
    model: "SA12IZL",
    vendor: "Tuya",
    description: "Smart smoke alarm",
    disable_default_response: true,
    // herdsman meta.timeout: requests of the generic write / command / reset wait 30 s
    timeout: 30000,

    exposes: [
        e::battery(),
        e::smoke().with_description("Smoke alarm status"),
        e::enum_("battery_level", access::STATE, ["low", "middle", "high"]).with_description("Battery level state"),
        e::binary("alarm", access::STATE_SET, true, false).with_description("Enable the alarm"),
        e::binary("silence_siren", access::STATE_SET, true, false).with_description("Silence the siren"),
    ],

    from_zigbee: [
        #{ cluster: "manuSpecificTuya", types: ["commandDataResponse", "commandDataReport"],
           convert: |msg, meta| {
               let result = #{};
               for dp_value in msg.data.dpValues {
                   let value = tuya::dp_value(dp_value);
                   switch dp_value.dp {
                       1 => result.smoke = value == 0,
                       15 => result.battery = value,
                       16 => result.silence_siren = value,
                       // `{0: true, 1: false}[value]`: undefined is left out
                       20 => switch value { 0 => result.alarm = true, 1 => result.alarm = false, _ => result.remove("alarm") },
                   }
               }
               result
           } },
    ],
    to_zigbee: [
        #{ key: ["silence_siren"], convert_set: |key, value, meta| tuya::send_dp(16, tuya::DP_BOOL, value) },
        #{ key: ["alarm"], convert_set: |key, value, meta| tuya::send_dp(20, tuya::DP_ENUM, if js_truthy(value) { 0 } else { 1 }) },
    ],

    extend: [
        tuya::base(),
    ],
});
