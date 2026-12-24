// Zemismart ZM-CSW032-D — Curtain/roller blind switch
// Port of the zigbee-herdsman-converters definition (src/devices/zemismart.ts, "ZM-CSW032-D").

// fzLocal.ZMCSW032D_cover_position: the switch reports 100 (opening), 0 (closing) and 50 (stopped).
// With the device options time_open and time_close (seconds) the position is estimated from the
// time since the last report (https://github.com/Koenkk/zigbee-herdsman-converters/pull/1336);
// without them only 0 and 100 are published.
fn local_cover_position() {
    #{ cluster: "closuresWindowCovering", types: ["attributeReport", "readResponse"],
       options: [
           e::invert_cover(),
           e::numeric("time_close", access::SET).with_description("Set the full closing time of the roller shutter (e.g. set it to 20) (value is in s)."),
           e::numeric("time_open", access::SET).with_description("Set the full opening time of the roller shutter (e.g. set it to 21) (value is in s)."),
       ],
       convert: |msg, meta| {
           let result = #{};
           let lift = msg.data.currentPositionLiftPercentage;
           let options = meta.options;
           // the time to set the middle position, in seconds
           let time_cover_set_middle = 60;
           if options.time_close != () && options.time_open != () {
               // herdsman's globalStore entry of the endpoint; `since: false` counts as 0
               let key = `position_${msg.endpoint}`;
               let entry = store_get(meta, key);
               if entry == () {
                   entry = #{ last_previous_action: -1, current_position: -1, since: 0 };
                   store_put(meta, key, entry);
               }
               // ignore if first action is middle and ignore action middle if previous action is middle
               if lift == 50 && ((entry.current_position == -1 && entry.last_previous_action == -1) || entry.last_previous_action == 50) {
                   log_warning("ZMCSW032D ignore action");
                   return ();
               }
               let current_position = entry.current_position;
               let last_previous_action = entry.last_previous_action;
               let now = date_now();
               let delta_time_sec = ((now - entry.since) / 1000.0).floor();
               entry.since = now;
               entry.last_previous_action = lift;
               if lift == 50 && delta_time_sec != time_cover_set_middle {
                   if last_previous_action == 100 {
                       // open
                       if current_position == -1 { current_position = 0; }
                       current_position = current_position + (delta_time_sec * 100) / js_number(options.time_open);
                   } else if last_previous_action == 0 {
                       // close
                       if current_position == -1 { current_position = 100; }
                       current_position = current_position - (delta_time_sec * 100) / js_number(options.time_close);
                   }
                   // Math.max(Math.min(position, 100), 0), NaN kept
                   if current_position > 100 { current_position = 100; }
                   current_position = math_max([current_position, 0]);
               }
               entry.current_position = current_position;
               if lift != () && lift != 50 {
                   // position cast float to int
                   result.position = js_int(current_position);
               } else if delta_time_sec != time_cover_set_middle {
                   result.position = js_int(current_position);
               } else {
                   entry.current_position = last_previous_action;
                   result.position = last_previous_action;
               }
               store_put(meta, key, entry);
               if js_truthy(options.invert_cover) { result.position = 100 - result.position; }
           } else if lift != () && lift != 50 {
               // previous solution without time_close and time_open
               result.position = if js_truthy(options.invert_cover) { 100 - lift } else { lift };
           }
           if "position" in result { result.state = if result.position == 0 { "CLOSE" } else { "OPEN" }; }
           result
       } }
}

// tzLocal.ZMCSW032D_cover_position: with time_open and time_close, a position between 0 and 100
// moves the cover for the time the distance takes, then stops it; without them it does nothing
fn local_tz_cover_position() {
    #{ key: ["position", "tilt"],
       convert_set: |key, value, meta| {
           assert_number(value, key);
           let options = meta.options;
           if options.time_close == () || options.time_open == () { return #{}; }
           let command = |name| zcl::command("closuresWindowCovering", name, #{});
           let old = meta.state.position;
           let actions = if value == 100 {
               [command.call("upOpen")]
           } else if value == 0 {
               [command.call("downClose")]
           } else if is_number(old) && old > value {
               assert_number(options.time_open);
               let time_before_stop = (old - value) * (options.time_open / 100.0) * 1000;
               [command.call("downClose"), zcl::wait(time_before_stop), command.call("stop")]
           } else if is_number(old) && old < value {
               assert_number(options.time_close);
               let time_before_stop = (value - old) * (options.time_close / 100.0) * 1000;
               [command.call("upOpen"), zcl::wait(time_before_stop), command.call("stop")]
           } else {
               []
           };
           #{ actions: actions, state: #{ position: value } }
       },
       convert_get: |key, meta| [zcl::read("closuresWindowCovering", [if key == "position" { "currentPositionLiftPercentage" } else { "currentPositionTiltPercentage" }])] }
}

device(#{
    zigbee_model: ["TS0302"],
    model: "ZM-CSW032-D",
    vendor: "Zemismart",
    description: "Curtain/roller blind switch",
    multi_endpoint: true,

    exposes: [
        e::cover().with_position(),
    ],

    from_zigbee: [
        local_cover_position(),
    ],
    to_zigbee: [
        tz::cover_state(),
        local_tz_cover_position(),
    ],

    configure: [
        zcl::bind("closuresWindowCovering", #{ endpoint: 1 }),
    ],
});
