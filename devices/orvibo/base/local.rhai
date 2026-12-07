// Converters local to herdsman's src/devices/orvibo.ts (`fzLocal`) that several definitions
// share. Scripts use them with `import "local";` as `local::fz_orvibo_raw_2()`; also the
// vendor extends of the switches (`local::switch_power_on_behavior()`).

// fzLocal.orvibo_raw_2: frames of cluster 23, byte 3 the button (1..7), byte 5 the press
// (0 click, 2 hold, 3 release; `undefined` otherwise)
fn fz_orvibo_raw_2() {
    #{ cluster: "23", types: ["raw"],
       convert: |msg, meta| {
           let raw = msg.data.raw;
           let button = raw.byte(3);
           if button < 1 || button > 7 { return (); }
           let action = switch raw.byte(5) { 0 => "click", 2 => "hold", 3 => "release", _ => "undefined" };
           if raw.len() <= 5 { action = "undefined"; }
           #{ action: `button_${button}_${action}` }
       } }
}

// clusterManuSpecificOrviboPowerOnBehavior: the custom cluster manuSpecificOrvibo2 (0xff00) with
// `powerOnBehavior`
fn cluster_power_on_behavior() {
    custom_cluster("manuSpecificOrvibo2", 0xff00, #{ "powerOnBehavior": #{ id: 1, type: 32 } })
}

// orviboSwitchPowerOnBehavior: `power_on_behavior` (1 off, 2 previous) of manuSpecificOrvibo2;
// the set publishes no state, the device answers the read
fn switch_power_on_behavior() {
    extend(#{
        exposes: [
            e::enum_("power_on_behavior", access::ALL, ["off", "previous"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
        ],
        from_zigbee: [#{ cluster: "manuSpecificOrvibo2", types: ["readResponse"],
            convert: |msg, meta| {
                let result = #{};
                let v = msg.data.powerOnBehavior;
                if type_of(v) == "i64" {
                    let behavior = switch v { 1 => "off", 2 => "previous" };
                    if behavior != () { result.power_on_behavior = behavior; }
                }
                result
            } }],
        to_zigbee: [#{ key: ["power_on_behavior"],
            convert_set: |key, value, meta| [zcl::write("manuSpecificOrvibo2", "powerOnBehavior", "uint8", get_from_lookup(value, [["off", 1], ["previous", 2]]))],
            convert_get: |key, meta| [zcl::read("manuSpecificOrvibo2", ["powerOnBehavior"])] }],
    })
}
