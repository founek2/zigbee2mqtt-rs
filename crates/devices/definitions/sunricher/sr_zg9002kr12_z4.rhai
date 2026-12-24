// Sunricher SR-ZG9002KR12-Z4 — Zigbee smart wall panel remote with 4 group buttons, 7 scene buttons and rotary knob
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts).
// Every command comes twice, unicast to the coordinator (group 0) and to the active group (353 to
// 356): only the group copy is handled, so `action_group` is always set and published once
// (herdsman `sunricherSrZG9002kr12z4GroupOnly`).

// sunricherSrZG9002kr12z4OnOffDebounceMs: the power button sends its on / off on every endpoint
// at once, a group button on one; herdsman collects a burst until 300 ms after its last command.
const DEBOUNCE_MS = 300;

// fz.command_move_to_level / command_move / command_step / command_stop for the group copy
fn level_group_only(types, native) {
    #{ cluster: "genLevelCtrl", types: types, options: [e::simulated_brightness()], convert: |msg, meta| {
        if msg.group_id == 0 { return (); }
        native.convert(msg, meta)
    } }
}

// fzLocal.sunricher_srzg9002kr12z4_color_temp_step / _hue_step: stepmode 1 is towards colder
// (lower) color temperatures and up in hue
fn fz_step(type_, down_on_1, up_on_1) {
    #{ cluster: "lightingColorCtrl", types: [type_], convert: |msg, meta| {
        if msg.group_id == 0 { return (); }
        #{
            action: if msg.data.stepmode == 1 { down_on_1 } else { up_on_1 },
            action_group: msg.group_id,
            action_step_size: msg.data.stepsize,
            action_transition_time: msg.data.transtime / 100.0,
        }
    } }
}

device(#{
    zigbee_model: ["HK-ZRC-K12&RS-TL"],
    model: "SR-ZG9002KR12-Z4",
    vendor: "Sunricher",
    description: "Zigbee smart wall panel remote with 4 group buttons, 7 scene buttons and rotary knob",

    exposes: [
        e::action(["power_on", "power_off", "on_1", "off_1", "on_2", "off_2", "on_3", "off_3", "on_4", "off_4", "brightness_move_to_level", "brightness_move_up", "brightness_move_down", "brightness_step_up", "brightness_step_down", "brightness_stop", "color_temperature_step_up", "color_temperature_step_down", "hue_step_up", "hue_step_down", "curtain_open", "curtain_close", "curtain_stop"]),
    ],

    from_zigbee: [
        // fzLocal.sunricher_srzg9002kr12z4_power_or_group_onoff: publishes from its timer (the
        // responder below), the converter itself returns nothing
        #{ cluster: "genOnOff", types: ["commandOn", "commandOff"], convert: |msg, meta| () },
        fz_step("commandStepColorTemp", "color_temperature_step_down", "color_temperature_step_up"),
        fz_step("commandStepHue", "hue_step_up", "hue_step_down"),
        // fzLocal.sunricher_srzg9002kr12z4_cover_commands
        #{ cluster: "closuresWindowCovering", types: ["commandUpOpen", "commandDownClose", "commandStop"], convert: |msg, meta| {
            if msg.group_id == 0 { return (); }
            let lookup = #{ commandUpOpen: "curtain_open", commandDownClose: "curtain_close", commandStop: "curtain_stop" };
            #{ action: lookup[msg.type], action_group: msg.group_id }
        } },
        level_group_only(["commandMoveToLevel", "commandMoveToLevelWithOnOff"], fz::command_move_to_level()),
        level_group_only(["commandMove", "commandMoveWithOnOff"], fz::command_move()),
        level_group_only(["commandStep", "commandStepWithOnOff"], fz::command_step()),
        level_group_only(["commandStop", "commandStopWithOnOff"], fz::command_stop()),
    ],

    responders: [
        // the simulated brightness of fz.command_move / command_stop, which herdsman's convert
        // starts and stops: for the group copy only
        #{
            cluster: "genLevelCtrl",
            types: ["commandMove", "commandMoveWithOnOff", "commandStop", "commandStopWithOnOff"],
            respond: |msg, meta| if msg.group_id == 0 { [] } else { fz::command_move().respond(msg, meta) },
        },
        // the burst of the power button: three endpoints or more are `power_<command>`, else
        // `<command>_<first endpoint>` with the group. herdsman forgets a burst when its timer
        // fires, 300 ms after the last command: a command later than that starts a new one.
        #{
            cluster: "genOnOff",
            types: ["commandOn", "commandOff"],
            respond: |msg, meta| {
                if msg.group_id == 0 { return []; }
                let command = if msg.type == "commandOn" { "on" } else { "off" };
                let key = `burst_${command}`;
                let now = date_now();
                let burst = store_get(meta, key);
                if burst == () || now - burst.last >= global::DEBOUNCE_MS {
                    burst = #{ endpoints: [] };
                }
                if !(msg.endpoint in burst.endpoints) { burst.endpoints.push(msg.endpoint); }
                burst.group = msg.group_id;
                burst.last = now;
                store_put(meta, key, burst);
                let payload = if burst.endpoints.len() >= 3 {
                    #{ action: `power_${command}` }
                } else {
                    #{ action: `${command}_${burst.endpoints[0]}`, action_group: burst.group }
                };
                [zcl::cancel_timers(key), zcl::timer(key, global::DEBOUNCE_MS, zcl::publish_state(payload))]
            },
        },
    ],

    extend: [
        battery(),
        commands_scenes(),
    ],

    // binds every endpoint's clusters to the coordinator, a failed bind only logged
    configure: [zcl::computed(|meta| {
        let actions = [];
        for ep in meta.device.endpoints {
            for cluster in ["genOnOff", "genLevelCtrl", "lightingColorCtrl", "closuresWindowCovering"] {
                actions.push(zcl::attempt([zcl::bind(cluster, #{ endpoint: ep.id })],
                    [zcl::warn(`Bind of ${cluster} on endpoint ${ep.id} failed: {error}`)]));
            }
        }
        actions
    })],
});
