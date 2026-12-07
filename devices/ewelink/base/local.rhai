// Modern extends local to herdsman's src/devices/ewelink.ts (`ewelinkExtend`). Scripts use them
// with `import "local";` as `local::countdown()`, `local::siren_alarm()`.

// ewelinkExtend.countdown: genOnOff onTime (1/10 s) as seconds; a set turns on with a timed off
// (onWithTimedOff, capped at 0xfffe), 0 turns off
fn countdown() {
    extend(#{
        exposes: [e::numeric("countdown", access::STATE_SET).with_unit("s").with_value_min(0).with_value_max(6500).with_value_step(1)
            .with_description("Turn the device on and automatically turn it off again after this many seconds (0 disables the timer)")],
        from_zigbee: [#{ cluster: "genOnOff", types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                let v = msg.data.onTime;
                if v == () { return (); }
                #{ countdown: math_round(v / 10.0) }
            } }],
        to_zigbee: [#{ key: ["countdown"],
            convert_set: |key, value, meta| {
                assert_number(value, key);
                let seconds = math_round(value);
                if seconds <= 0 {
                    return #{ actions: [zcl::command("genOnOff", "off", #{})], state: #{ state: "OFF", countdown: 0 } };
                }
                let ontime = min(seconds * 10, 0xfffe).to_int();
                #{ actions: [zcl::command("genOnOff", "onWithTimedOff", #{ ctrlbits: 0, ontime: ontime, offwaittime: 0 })],
                   state: #{ state: "ON", countdown: ontime / 10 } }
            },
            convert_get: |key, meta| [zcl::read("genOnOff", ["onTime"])] }],
    })
}

// ewelinkExtend.sirenAlarm: the siren as genOnOff; configure sets up onOff reporting, a failure
// only skips it
fn siren_alarm() {
    extend(#{
        exposes: [e::binary("alarm", access::ALL, true, false).with_description("Turn the siren alarm on or off")],
        from_zigbee: [#{ cluster: "genOnOff", types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                let v = msg.data.onOff;
                if v == () { return (); }
                #{ alarm: v == 1 }
            } }],
        to_zigbee: [#{ key: ["alarm"],
            convert_set: |key, value, meta| {
                let alarm = value == true || value == "ON";
                #{ actions: [zcl::command("genOnOff", if alarm { "on" } else { "off" }, #{})], state: #{ alarm: alarm } }
            },
            convert_get: |key, meta| [zcl::read("genOnOff", ["onOff"])] }],
        configure: [zcl::attempt([zcl::setup_reporting(#{ cluster: "genOnOff", attribute: "onOff",
            config: #{ min: "MIN", max: "MAX", change: 1 }, access: "GET" })])],
    })
}
