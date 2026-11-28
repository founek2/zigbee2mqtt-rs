// GIEX QT06_2 — Water irrigation valve
// Port of the zigbee-herdsman-converters definition (src/devices/giex.ts) with its legacy
// converters (lib/legacy.ts `giexWaterValve`), Tuya datapoints decoded / sent in Rhai.

// Tuya datapoints (dataPoints.giexWaterValve)
fn giex_dp(name) {
    switch name {
        "mode" => 1,
        "state" => 2,
        "irrigation_start_time" => 101,
        "irrigation_end_time" => 102,
        "cycle_irrigation_num_times" => 103,
        "irrigation_target" => 104,
        "cycle_irrigation_interval" => 105,
        "current_temperature" => 106,
        "battery" => 108,
        "water_consumed" => 111,
        "last_irrigation_duration" => 114,
    }
}

// legacy.fromZigbee.giexWaterValve: like herdsman, the first known datapoint of a message wins
fn giex_from_zigbee(msg) {
    for dp_value in msg.data.dpValues {
        let value = tuya::dp_value(dp_value);
        switch dp_value.dp {
            2 => return #{ state: if value { "ON" } else { "OFF" } },
            1 => return #{ mode: if value { "capacity" } else { "duration" } },
            104 => return #{ irrigation_target: value },
            103 => return #{ cycle_irrigation_num_times: value },
            105 => return #{ cycle_irrigation_interval: value },
            111 => return #{ water_consumed: value },
            101 => return #{ irrigation_start_time: value },
            102 => return #{ irrigation_end_time: value },
            // remove the meaningless ",0" suffix
            114 => return #{ last_irrigation_duration: value.split(",")[0] },
            108 => return #{ battery: value },
            // not a valid temperature reading (misdocumented, usage unclear)
            106 => return (),
        }
    }
    ()
}

// legacy.toZigbee.giexWaterValve
fn giex_to_zigbee(key, value, meta) {
    switch key {
        "state" => #{ actions: [tuya::send_dp(giex_dp(key), tuya::DP_BOOL, value == "ON")] },
        "mode" => #{ actions: [tuya::send_dp(giex_dp(key), tuya::DP_BOOL, value == "capacity")], state: #{ mode: value } },
        "irrigation_target" => {
            // _TZE200_a7sghmms: the irrigation time should not be less than 10 s (GiEX advice)
            let target = if value > 0 && value < 10 && meta.state.mode == "duration" { 10 } else { value };
            #{ actions: [tuya::send_dp(giex_dp(key), tuya::DP_VALUE, target)], state: #{ irrigation_target: target } }
        }
        _ => {
            let state = #{};
            state[key] = value;
            #{ actions: [tuya::send_dp(giex_dp(key), tuya::DP_VALUE, value)], state: state }
        }
    }
}

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_a7sghmms" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_a7sghmms" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_7ytb3h8u" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_7ytb3h8u" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_7ytb3h8u" },
    ],
    model: "QT06_2",
    vendor: "GIEX",
    description: "Water irrigation valve",
    white_label: [#{
        vendor: "GIEX", model: "GX02", description: "Water valve",
        fingerprint: [#{ manufacturer_name: "_TZE204_7ytb3h8u" }, #{ manufacturer_name: "_TZE284_7ytb3h8u" }, #{ manufacturer_name: "_TZE200_7ytb3h8u" }],
    }],

    exposes: [
        e::battery(),
        e::binary("state", access::STATE_SET, "ON", "OFF").with_description("State"),
        e::enum_("mode", access::STATE_SET, ["duration", "capacity"]).with_description("Irrigation mode"),
        e::numeric("cycle_irrigation_num_times", access::STATE_SET).with_value_min(0).with_value_max(100)
            .with_description("Number of cycle irrigation times, set to 0 for single cycle"),
        e::text("irrigation_start_time", access::STATE).with_description("Last irrigation start time"),
        e::text("irrigation_end_time", access::STATE).with_description("Last irrigation end time"),
        e::text("last_irrigation_duration", access::STATE).with_description("Last irrigation duration"),
        e::numeric("water_consumed", access::STATE).with_unit("L").with_description("Last irrigation water consumption"),
        e::numeric("irrigation_target", access::STATE_SET).with_value_min(0).with_value_max(43200).with_unit("seconds or litres")
            .with_description("Irrigation target, duration in seconds or capacity in litres (depending on mode), set to 0 to leave the valve on indefinitely, for safety reasons the target will be forced to a minimum of 10 seconds in duration mode"),
        e::numeric("cycle_irrigation_interval", access::STATE_SET).with_value_min(0).with_value_max(43200).with_unit("sec")
            .with_description("Cycle irrigation interval"),
    ],

    from_zigbee: [
        #{ cluster: "manuSpecificTuya", types: ["commandDataResponse", "commandDataReport"], convert: |msg, meta| giex_from_zigbee(msg) },
    ],
    to_zigbee: [
        #{
            key: ["mode", "irrigation_target", "state", "cycle_irrigation_num_times", "cycle_irrigation_interval"],
            convert_set: |key, value, meta| giex_to_zigbee(key, value, meta),
        },
    ],

    extend: [tuya::base(#{ force_time_updates: true, time_start: "1970" })],
});
