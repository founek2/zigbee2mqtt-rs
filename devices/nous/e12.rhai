// Nous E12 — Carbon monoxide alarm
// Port of the zigbee-herdsman-converters definition (src/devices/nous.ts).

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_sonkaxrd" },
    ],
    model: "E12",
    vendor: "Nous",
    description: "Carbon monoxide alarm",
    extend: [
        tuya::base(),
        tuya::datapoints([
        [1, "carbon_monoxide", "trueFalseEnum0"],  // co_status
        [2, "carbon_monoxide_value", "raw"],  // co_value
        [8, "test", #{ lookup: #{ test: true, idle: false } }],  // self_checking
        [9, "testing", "trueFalseEnum0"],  // checking_result
        [10, "warming_up", "fault"],  // preheat: `!!v`, reset by the responder below
        [11, "fault", "fault"],  // fault - bitmap, no info from Tuya
        [12, "end_of_life", "trueFalseInvert"],  // lifecycle
        [14, "battery_state", "batteryState"],
        ]),
    ],
    exposes: [
        e::binary("carbon_monoxide", access::STATE, true, false).with_description("Indicates if CO level and exposure time are above safety limits, triggering the alarm"),
        e::numeric("carbon_monoxide_value", access::STATE).with_unit("ppm").with_description("Current CO concentration"),
        e::binary("warming_up", access::STATE, true, false).with_description("Sensor preheating status: Takes 120 to complete after power on"),
        e::enum_("test", access::STATE_SET, ["test"]).with_label("Test device").with_description("Triggers the self-checking process: Beeps 4 times and takes 20 seconds to complete"),
        e::binary("testing", access::STATE, true, false).with_description("Indicates if self-checking is currently running"),
        e::binary("fault", access::STATE, true, false).with_description("Sensor fault indicator").with_category("diagnostic"),
        e::binary("end_of_life", access::STATE, true, false).with_description("Indicates whether the sensor is past its certified service life (10 years) and should be replaced"),
        e::enum_("battery_state", access::STATE, ["low", "medium", "high"]).with_description("State of the battery").with_category("diagnostic"),
    ],
    // preheat: herdsman's converter publishes `warming_up: false` 120 s after it turned on
    responders: [#{
        cluster: "manuSpecificTuya",
        types: ["commandDataResponse", "commandDataReport", "commandActiveStatusReport", "commandActiveStatusReportAlt"],
        respond: |msg, meta| {
            let actions = [];
            for dp in msg.data.dpValues {
                // `if (!v) return false` (JavaScript truthiness)
                let v = tuya::dp_value(dp);
                let on = if type_of(v) == "bool" { v } else { v != 0 };
                if dp.dp == 10 && on {
                    actions.push(zcl::timer("warming_up", 120000, zcl::publish_state(#{ warming_up: false })));
                }
            }
            actions
        },
    }],
});
