// boschBmctExtend (herdsman's src/lib/bosch.ts) of the in-wall modules BMCT-DZ and BMCT-RZ.
// The exposes depend on attributes cached on endpoint 1.

import "general";

const CLUSTER = "boschEnergyDevice";
const UNLOCKED_LOCKED = [["UNLOCKED", 0], ["LOCKED", 1]];

fn cached(device, attribute) {
    cluster_attribute_value(device.get_endpoint(1), global::CLUSTER, attribute)
}

// The name of the switch type set on the device
fn selected_switch_type(device, switch_types) {
    get_from_lookup_by_value(cached(device, "switchType") ?? 0, switch_types)
}

// switchType({switchTypeLookup})
fn switch_type(switch_types) {
    extend(#{
        exposes: |device, options| {
            if is_dummy_device(device) { return []; }
            let supported = general::keys(switch_types);
            if device.model_id == "RBSH-MMR-ZB-EU" {
                let pulse_length = cached(device, "pulseLength");
                if pulse_length != () && pulse_length > 0 { supported = supported.filter(|t| t != "rocker_switch"); }
            }
            [e::enum_("switch_type", access::ALL, supported)
                .with_label("Connected switch type")
                .with_description("Select which switch type is connected to the module. Please keep in mind that the available options may depend on the selected device mode.")
                .with_category("config")]
        },
        from_zigbee: [#{
            cluster: global::CLUSTER, types: ["attributeReport", "readResponse"],
            convert: |msg, meta| if msg.data.switchType == () { #{} } else {
                #{ switch_type: get_from_lookup_by_value(msg.data.switchType, switch_types) }
            },
        }],
        responders: [switch_type_changed()],
        to_zigbee: [#{
            key: ["switch_type"],
            convert_set: |key, value, meta| {
                let selected = get_from_lookup(value, switch_types);
                let actions = [];
                if meta.device.meta.switchType != selected {
                    for ep in meta.device.endpoints {
                        if !(0xfca0 in ep.input_clusters) { continue; }
                        actions.push(zcl::write(global::CLUSTER, [["switchMode", 0], ["childLock", 0]], #{ endpoint: ep.id }));
                        actions.push(zcl::read(global::CLUSTER, ["switchMode", "childLock"], #{ endpoint: ep.id }));
                    }
                }
                actions.push(zcl::write(global::CLUSTER, [["switchType", selected]]));
                actions.push(zcl::read(global::CLUSTER, ["switchType"]));
                #{ actions: actions, state: #{ switch_type: value } }
            },
            convert_get: |key, meta| zcl::read(global::CLUSTER, ["switchType"]),
        }],
        configure: [zcl::read(global::CLUSTER, ["switchType"], #{ endpoint: 1 })],
    })
}

// The exposes follow the switch type: `device.meta.switchType = ..; meta.deviceExposesChanged()`
fn switch_type_changed() { meta_changed("switchType") }

fn meta_changed(attribute) {
    #{ cluster: global::CLUSTER, types: ["attributeReport", "readResponse"],
       respond: |msg, meta| {
           let value = msg.data[attribute];
           if value == () || value == meta.device.meta[attribute] { return []; }
           [zcl::set_device_meta(attribute, value), zcl::exposes_changed()]
       } }
}

// e.action_duration()
fn action_duration() {
    e::numeric("action_duration", access::STATE).with_unit("s").with_description("Triggered action duration in seconds").with_category("diagnostic")
}

// reportSwitchAction({switchTypeLookup, hasDualSwitchInputs: false})
fn report_switch_action(switch_types) {
    extend(#{
        exposes: |device, options| {
            if is_dummy_device(device) { return []; }
            let selected = selected_switch_type(device, switch_types);
            if selected.contains("button") { return [e::action(["press_released", "hold", "hold_released"]), action_duration()]; }
            if selected.contains("rocker_switch") { return [e::action(["opened", "closed"])]; }
            []
        },
        from_zigbee: [fz_switch_action(false)],
    })
}

// The raw switch reports; with `dual` inputs command 3 is the left and 4 the right one
fn fz_switch_action(dual) {
    #{ cluster: global::CLUSTER, types: ["raw"],
       convert: |msg, meta| {
           let frame = msg.data.raw;
           let command = frame.byte(4);
           if command != 3 && command != 4 { return (); }
           let duration = frame.byte(6) / 10.0;
           let state = switch frame.byte(5) {
               0 => "press_released",
               1 => if duration != 0.0 { "hold" } else { "hold_released" },
               2 => "closed",
               3 => "opened",
           };
           if dual { state = `${js_text(state)}_${if command == 3 { "left" } else { "right" }}`; }
           let result = #{ action_duration: duration };
           if state != () { result.action = state; }
           result
       } }
}

// switchMode({switchModeLookup, switchTypeLookup})
fn switch_mode(switch_modes, switch_types) {
    extend(#{
        exposes: |device, options| {
            if is_dummy_device(device) || selected_switch_type(device, switch_types) == "none" { return []; }
            [e::enum_("switch_mode", access::ALL, general::keys(switch_modes))
                .with_description("Decouple the switch from the corresponding output to use it for other purposes. Please keep in mind that the available options may depend on the used switch type.")
                .with_category("config")]
        },
        from_zigbee: [#{
            cluster: global::CLUSTER, types: ["attributeReport", "readResponse"],
            convert: |msg, meta| if msg.data.switchMode == () { #{} } else {
                #{ switch_mode: get_from_lookup_by_value(msg.data.switchMode, switch_modes) }
            },
        }],
        to_zigbee: [#{
            key: ["switch_mode"],
            convert_set: |key, value, meta| #{
                actions: [zcl::write(global::CLUSTER, [["switchMode", get_from_lookup(value, switch_modes)]])],
                state: #{ switch_mode: value },
            },
            convert_get: |key, meta| zcl::read(global::CLUSTER, ["switchMode"]),
        }],
        configure: [zcl::read(global::CLUSTER, ["switchMode"], #{ endpoint: 1 })],
    })
}

// childLock(): herdsman publishes the raw number (0 / 1) of a report
fn child_lock() {
    extend(#{
        exposes: |device, options| {
            if is_dummy_device(device) || (cached(device, "switchType") ?? 0) == 0 { return []; }
            [e::binary("child_lock", access::ALL, "LOCKED", "UNLOCKED")
                .with_description("Enables/disables physical input on the switch").with_category("config")]
        },
        from_zigbee: [#{
            cluster: global::CLUSTER, types: ["attributeReport", "readResponse"],
            convert: |msg, meta| if msg.data.childLock == () { #{} } else { #{ child_lock: msg.data.childLock } },
        }],
        to_zigbee: [#{
            key: ["child_lock"],
            convert_set: |key, value, meta| #{
                actions: [zcl::write(global::CLUSTER, [["childLock", get_from_lookup(value, global::UNLOCKED_LOCKED)]])],
                state: #{ child_lock: value },
            },
            convert_get: |key, meta| zcl::read(global::CLUSTER, ["childLock"]),
        }],
        configure: [zcl::read(global::CLUSTER, ["childLock"], #{ endpoint: 1 })],
    })
}
