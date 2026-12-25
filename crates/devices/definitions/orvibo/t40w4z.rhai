// ORVIBO T40W4Z — MixSwitch 4 gangs
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "T40W4Z").
// Its six switches can each recall a scene and switch a relay, set with the option
// `switch_actions` (`orviboSwitchRewiring`): a change of the option sends the changed switches'
// actions to endpoint 7, and a recalled scene publishes the relay state it changed.

fn endpoint_names() { ["left_up", "left_down", "center_up", "center_down", "right_up", "right_down"] }

// `args.endpoints` (switch ids) and `args.endpointIds` (relay number → endpoint name)
fn switch_id(name) { endpoint_names().index_of(|n| n == name) + 1 }
fn relay_endpoint(relay) { if type_of(relay) == "i64" && relay >= 1 && relay <= 6 { endpoint_names()[relay - 1] } else { () } }

fn switch_actions_option() {
    let composite = e::composite("switch_actions", "switch_actions", access::SET).with_description("Switch actions");
    for name in endpoint_names() {
        composite = composite.with_feature(
            e::composite(name, name, access::SET)
                .with_description("Set which scene and/or relay switch press should execute")
                .with_feature(e::numeric("sceneid", access::SET).with_value_min(0).with_value_max(255).with_description("Scene id to recall. Set to 0 to recall none."))
                .with_feature(e::numeric("sceneturnoffrelay", access::SET).with_value_min(0).with_value_max(4).with_description("Relay id which set sceneid will change to off when scene is recalled. Set to 0 if no relay is affected by the scene."))
                .with_feature(e::numeric("relaynumber", access::SET).with_value_min(0).with_value_max(4).with_description("Relay number to act on. Set to 0 to act on none."))
                .with_feature(e::numeric("relayaction", access::SET).with_value_min(0).with_value_max(2).with_description("Relay operation to execute. 0 = OFF, 1 = ON, 2 = TOGGLE.")));
    }
    composite.with_feature(e::binary("forceupdate", access::SET, true, false).with_description("Force of all switches update when applying changes. When turned off only changed switches will be affected."))
}

// The switch can both recall a scene and switch a relay; it then publishes no state for the
// relay, so the state is derived from the option.
fn switch_rewiring_recall() {
    #{ cluster: "genScenes", types: ["commandRecall"], options: [switch_actions_option()],
       convert: |msg, meta| {
           if already_processed(msg, meta) { return (); }
           let payload = #{ action: postfix_with_endpoint_name(`recall_${msg.data.sceneid}`, msg, meta) };
           add_action_group(payload, msg);
           let actions = meta.options.switch_actions;
           if actions == () || actions == false || actions == 0 || actions == "" { return (); }
           let setting = |name| if type_of(actions[name]) == "map" { actions[name] } else { #{} };
           let affected = endpoint_names().filter(|name| setting.call(name).sceneid == msg.data.sceneid);
           // `distinct(..)` by `${relaynumber}_${relayaction}`
           let relays = [];
           let seen = [];
           for name in affected {
               let s = setting.call(name);
               let key = `${s.relaynumber ?? "undefined"}_${s.relayaction ?? "undefined"}`;
               if !seen.contains(key) { seen.push(key); relays.push(s); }
           }
           if relays.len() > 1 {
               log_warning("Switch has multiple endpoints set-up to recall same scene with different relay configurations. We are unable to figure out which relay state might have changed.");
           } else if relays.len() == 1 {
               let relay = relays[0];
               let name = relay_endpoint(relay.relaynumber);
               let key = `state_${name ?? "undefined"}`;
               payload[key] = if relay.relayaction == 0 { "OFF" } else if relay.relayaction == 1 { "ON" } else if meta.state[key] == "ON" { "OFF" } else { "ON" };
           }
           let turn_off = if affected.len() > 0 { setting.call(affected[0]).sceneturnoffrelay } else { () };
           if type_of(turn_off) == "i64" || type_of(turn_off) == "f64" {
               payload[`state_${relay_endpoint(turn_off) ?? "undefined"}`] = "OFF";
           }
           payload
       } }
}

// `hexToBytes(device.ieeeAddr).reverse()`
fn reversed_ieee(ieee) {
    let hex = if ieee.starts_with("0x") { ieee.sub_string(2) } else { ieee };
    if hex.len() % 2 != 0 { hex = "0" + hex; }
    let bytes = [];
    for i in 0..hex.len() / 2 { bytes.insert(0, js_parse_int(hex.sub_string(i * 2, 2), 16).to_int()); }
    bytes
}

fn orvibo_command(name, data) {
    zcl::command("manuSpecificOrvibo", name, #{ data: data }, #{ endpoint: 7 })
}

fn truthy(v) { v != () && v != false && v != 0 && v != "" }

// `onEvent` of `deviceOptionsChanged`: herdsman awaits each command, so the first failure skips
// the rest.
fn switch_rewiring_options_changed(meta) {
    let from_actions = meta.event_data.from.switch_actions;
    let to_actions = meta.event_data.to.switch_actions;
    if !truthy(to_actions) { return []; }
    let force_update = to_actions.forceupdate;
    // `endpointsOptionsFrom[endpointName]` of undefined
    if from_actions == () { throw "Cannot read properties of undefined (reading 'left_up')"; }
    let steps = [];
    for name in endpoint_names() {
        let from = from_actions[name];
        let to = to_actions[name];
        if !truthy(to) && !truthy(from) && !truthy(force_update) { break; }
        to = if type_of(to) == "map" { to } else { #{} };
        for k in ["sceneid", "relaynumber", "relayaction"] { if !truthy(to[k]) { to[k] = 0; } }
        from = if type_of(from) == "map" { from } else { #{} };
        if from.sceneid != to.sceneid || from.relaynumber != to.relaynumber || from.relayaction != to.relayaction || truthy(force_update) {
            let id = switch_id(name);
            steps.push(orvibo_command("clearSwitchAction", [id, 0, 0]));
            if truthy(to.sceneid) {
                steps.push(orvibo_command("setSwitchScene", [id, 0, 0, 0, 0, to.sceneid]));
            }
            if truthy(to.relaynumber) {
                steps.push(orvibo_command("setSwitchRelay", [id, 0, 0] + reversed_ieee(meta.device.ieee_address) + [to.relaynumber, 4, 1, 6, 0, 1, to.relayaction]));
            }
        }
    }
    if steps.is_empty() { [] } else { [zcl::attempt(steps, [zcl::rethrow()])] }
}

device(#{
    zigbee_model: ["20513b10079f4cc68cffb8b0dc6d3277", "c2ea8c76f9fe40e5a7de5e8fb8dfb765"],
    model: "T40W4Z",
    vendor: "ORVIBO",
    description: "MixSwitch 4 gangs",

    extend: [
        custom_cluster("manuSpecificOrvibo", 23, #{  }, #{ commands: #{ "setSwitchRelay": #{ id: 0, parameters: [#{ "name": "data", "type": 1008 }] }, "clearSwitchAction": #{ id: 2, parameters: [#{ "name": "data", "type": 1008 }] }, "setSwitchScene": #{ id: 4, parameters: [#{ "name": "data", "type": 1008 }] } } }),
        device_endpoints(#{ endpoints: [["left_up", 1], ["left_down", 2], ["center_up", 3], ["center_down", 4], ["right_up", 5], ["right_down", 6]] }),
        on_off(#{ power_on_behavior: false, configure_reporting: false, endpoint_names: ["left_up", "left_down", "center_up", "center_down", "right_up", "right_down"] }),
        extend(#{
            from_zigbee: [switch_rewiring_recall()],
            on_event: [#{ events: ["deviceOptionsChanged"], actions: |event, meta| switch_rewiring_options_changed(meta) }],
        }),
        commands_scenes(),
    ],
});
