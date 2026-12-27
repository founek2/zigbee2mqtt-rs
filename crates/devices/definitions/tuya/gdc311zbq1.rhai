// Tuya GDC311ZBQ1 — LoraTap garage door opener with wireless sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "GDC311ZBQ1").
// legacy.fz/tz.matsee_garage_door_opener in Rhai: every datapoint of a message.

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_wfxuhoea" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_wfxuhoea" },
    ],
    model: "GDC311ZBQ1",
    vendor: "Tuya",
    description: "LoraTap garage door opener with wireless sensor",
    white_label: [
        #{ vendor: "LoraTap", model: "GDC311ZBQ1" },
    ],

    exposes: [
        e::binary("trigger", access::STATE_SET, true, false).with_description("Trigger the door movement"),
        e::binary("garage_door_contact", access::STATE, false, true).with_description("Indicates if the garage door contact is closed (= true) or open (= false)"),
    ],

    from_zigbee: [
        #{ cluster: "manuSpecificTuya", types: ["commandDataResponse", "commandDataReport"],
           convert: |msg, meta| {
               let result = #{};
               for dp_value in msg.data.dpValues {
                   let value = tuya::dp_value(dp_value);
                   switch dp_value.dp {
                       1 => result.action = "trigger",
                       3 => result.garage_door_contact = !js_truthy(value),
                       // datapoint 12 reports a garage door status (open, closed), but it is very naive
                       // and misleading
                   }
               }
               result
           } },
    ],
    to_zigbee: [
        #{ key: ["trigger"],
           convert_set: |key, value, meta| {
               let trigger = meta.message.trigger;
               let state = if trigger != () { trigger } else { true };
               #{ actions: [tuya::send_dp(1, tuya::DP_BOOL, state)], state: #{ trigger: state } }
           } },
        tuya::tz_data_point_test(),
    ],

    configure: [
        tuya::configure_magic_packet(),
        zcl::bind("genBasic", #{ endpoint: 1 }),
    ],
});
