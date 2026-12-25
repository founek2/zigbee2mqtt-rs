// Lidl HG06467 — Melinera smart LED string lights
// Port of the zigbee-herdsman-converters definition (src/devices/lidl.ts, "HG06467", the extend
// `hg06467()` of src/lib/lidl.ts).
// White light, a static color or an animated effect with a palette of up to 6 colors, on Tuya
// datapoints (1 power, 2 mode, 3 white brightness, 5 color, 6 effect).
// zigbee2mqtt handles SET messages concurrently, each with the state from when it arrived, and
// HA's palette entities send a color and then ON as two messages: the computed state is kept for
// 10 s (`hg06467State`) so that overlapping commands build on each other. The string echoes each
// write, sometimes after a newer one was sent: only the echo of the latest write per datapoint is
// published (`hg06467Sent`).
// Difference: the sent values are all recorded when the `/set` is converted, where herdsman
// records each just before its write (after the earlier writes succeeded); a failed write clears
// the kept state unless a newer one replaced it, as in herdsman.

// `list.indexOf(value)` (Rhai's `index_of` takes a string as a function name)
fn position(list, value) {
    for i in 0..list.len() { if list[i] == value { return i; } }
    -1
}

fn modes() { ["white", "color", "effect"] }

fn effects() {
    ["steady", "snow", "rainbow", "snake", "twinkle", "firework", "horizontal_flag", "waves",
     "updown", "vintage", "fading", "collide", "strobe", "sparkles", "carnaval", "glow"]
}

fn palette_keys() {
    ["effect_color_1", "effect_color_2", "effect_color_3", "effect_color_4", "effect_color_5", "effect_color_6"]
}

fn effect_keys() { ["effect_name", "effect_speed", "gradient"] + palette_keys() }

fn light_keys() { ["light_mode", "brightness", "white", "color", "effect"] + effect_keys() }

// `Math.round(value).toString(16).padStart(width, "0")`
fn hex(value, width) {
    let text = js_string(math_round(value), 16);
    while text.len() < width { text = "0" + text; }
    text
}

// `Math.round((value * to) / from)`
// JavaScript divides as floats, Rhai integers as integers
fn scale(value, from, to) { math_round(value * to / (from * 1.0)) }

// `utils.numberWithinRange(number, min, max)`
fn within(number, min, max) { if number > max { max } else if number < min { min } else { number } }

fn red() { #{ r: 255, g: 0, b: 0 } }

fn white() { #{ r: 255, g: 255, b: 255 } }

fn is_black(color) { color.r == 0 && color.g == 0 && color.b == 0 }

fn active_colors(slots) { slots.filter(|slot| slot.on).map(|slot| slot.color) }

fn is_switch(value) { value == "ON" || value == "OFF" }

fn rgb_hex(color) { `#${hex(color.r, 2)}${hex(color.g, 2)}${hex(color.b, 2)}` }

// `recentState(entity)`: the state kept by the last commands, for 10 s
fn recent_state(meta) {
    let recent = store_get(meta, "hg06467State");
    if recent != () && date_now() - recent.time < 10000 { recent.state } else { #{} }
}

// `remember(entity, update)`
fn remember(meta, update) {
    store_put(meta, "hg06467State", #{ state: recent_state(meta) + update, time: date_now() });
    #{ state: update }
}

fn parse_hex(value) {
    assert_string(value, "color");
    if !regex_test(`^#[\da-f]{6}$`, value, "i") {
        throw `'${value}' is not a hex RGB color, e.g. #ff8000`;
    }
    #{ r: js_parse_int(value.sub_string(1, 2), 16).to_int(),
       g: js_parse_int(value.sub_string(3, 2), 16).to_int(),
       b: js_parse_int(value.sub_string(5, 2), 16).to_int() }
}

// A list of colors fills positions 1..n; later positions are switched off but keep their color.
fn fill_slots(colors, previous) {
    let slots = [];
    for i in 0..6 {
        slots.push(if i < colors.len() { #{ color: colors[i], on: true } }
                   else { #{ color: if previous == () { () } else { previous[i].color }, on: false } });
    }
    slots
}

fn effect_state(settings) {
    let on = [];
    for (slot, i) in settings.slots { if slot.on { on.push(i + 1); } }
    let state = #{
        effect_name: settings.effect,
        effect_speed: settings.speed,
        // The palette sent to the device, for Z2M's gradient editor.
        gradient: active_colors(settings.slots).map(|c| rgb_hex(c)),
        effect_colors_on: on,
    };
    // HA discovery would insert nulls for missing properties, so a position without a color is
    // published as black (and is never on).
    for (key, i) in palette_keys() {
        let color = settings.slots[i].color;
        state[key] = if color != () { rgb_hex(color) } else { "#000000" };
    }
    state
}

fn cached_effect(state) {
    if state.effect_name == () || type_of(state.effect_colors_on) != "array" { return (); }
    let slots = [];
    for (key, i) in palette_keys() {
        let on = state.effect_colors_on.contains(i + 1);
        let color = if state[key] == () { () } else { parse_hex(state[key]) };
        // Black stands for "no color" unless the position is on.
        slots.push(#{ color: if on || (color != () && !is_black(color)) { color } else { () }, on: on });
    }
    #{ effect: state.effect_name, speed: state.effect_speed ?? 50, slots: slots }
}

// `channel(value = 0)` of a legacy color
fn channel(value) {
    let value = value ?? 0;
    assert_number(value, "color");
    within(math_round(value), 0, 255)
}

fn effect_input(message, previous) {
    // The legacy nested command {effect: {effect, speed, colors}} is still accepted.
    let legacy = if type_of(message.effect) == "map" { message.effect } else { #{} };
    let slots = if previous != () { previous.slots } else { fill_slots([red()], ()) };
    if legacy.colors != () {
        // Round and clamp: the stored palette must stay valid #rrggbb for later commands.
        slots = fill_slots(legacy.colors.map(|c| #{ r: channel(c.r), g: channel(c.g), b: channel(c.b) }), slots);
    }
    if message.gradient != () {
        slots = fill_slots(message.gradient.map(|v| parse_hex(v)), slots);
    }
    for (key, i) in palette_keys() {
        let value = message[key];
        // OFF excludes a position but keeps its color. ON restores an off position, using white
        // if its color is missing or black. A HEX value sets and enables the position.
        if value == "OFF" {
            slots[i].on = false;
        } else if value == "ON" {
            let color = slots[i].color;
            if !slots[i].on {
                slots[i] = #{ color: if color != () && !is_black(color) { color } else { white() }, on: true };
            }
        } else if value != () {
            slots[i] = #{ color: parse_hex(value), on: true };
        }
    }
    let effect = message.effect_name ?? legacy.effect ?? (if previous != () { previous.effect } else { () }) ?? "steady";
    validate_value(effect, effects());
    let speed = message.effect_speed ?? legacy.speed ?? (if previous != () { previous.speed } else { () }) ?? 50;
    assert_number(speed, "effect_speed");
    #{ effect: effect, speed: within(speed, 0, 100), slots: slots }
}

// The datapoint sends of a SET; a failure clears the kept state unless a newer command replaced it.
fn send(meta, sends, own) {
    let sent = store_get(meta, "hg06467Sent", #{});
    let actions = [];
    for s in sends {
        sent[`${s[0]}`] = `${s[2]}`;
        actions.push(tuya::send_dp(s[0], s[1], s[2]));
    }
    store_put(meta, "hg06467Sent", sent);
    [zcl::attempt(actions, [
        zcl::computed(|meta| {
            let now = store_get(meta, "hg06467State");
            if now != () && json_stringify(now) == own { store_clear(meta, "hg06467State"); }
            []
        }),
        zcl::rethrow(),
    ])]
}

fn to_light() {
    #{ key: light_keys(),
       convert_set: |key, value, meta| {
           // Z2M calls this converter once per message, whichever of its keys comes first.
           let message = meta.message;
           let state = meta.state + recent_state(meta);
           let previous = cached_effect(state);
           // HA switches palette positions with plain ON/OFF, also for "turn off all lights", and
           // sends ON after each color edit. Outside effect mode this and the speed only update
           // the stored settings for the next effect; an unchanged palette sends nothing.
           let stored_only = light_keys().all(|k| message[k] == () || k == "effect_speed" || (palette_keys().contains(k) && is_switch(message[k])));
           if stored_only {
               let next = effect_state(effect_input(message, previous));
               if message.effect_speed == () && previous != () && join(next.effect_colors_on, ",") == join(state.effect_colors_on, ",") {
                   return ();
               }
               if state.light_mode != "effect" { return remember(meta, next); }
           }
           let has_effect = message.effect != () || effect_keys().some(|k| message[k] != ());
           let requested = if has_effect { "effect" } else if message.color != () { "color" } else { () };
           let mode = if message.white != () { "white" } else { message.light_mode ?? requested ?? state.light_mode ?? "white" };
           validate_value(mode, modes());
           let brightness = message.white ?? message.brightness;
           if brightness != () { assert_number(brightness, "brightness"); }
           // Brightness does not change an effect. It is kept and applied when the effect is left.
           if mode == "effect" && !has_effect && message.light_mode == () && brightness != () {
               return remember(meta, #{ brightness: within(brightness, 0, 254) });
           }
           let result = #{ light_mode: mode, color_mode: if mode == "white" { "white" } else { "hs" } };
           let leaving_effect = if state.light_mode == "effect" && is_number(state.brightness) { state.brightness } else { () };
           // Encode everything before sending even the mode command.
           let data = ();
           if mode == "white" {
               let level = brightness ?? leaving_effect;
               if level != () {
                   result.brightness = within(level, 0, 254);
                   result.white_brightness = result.brightness;
               } else if state.white_brightness != () {
                   result.brightness = state.white_brightness;
               }
           } else if mode == "color" {
               let color = if type_of(message.color) == "map" { message.color } else { #{} };
               let previous_color = if type_of(state.color) == "map" { state.color } else { #{} };
               let hue = math_round(color.h ?? color.hue ?? previous_color.hue ?? 0) % 360;
               let saturation = within(color.s ?? color.saturation ?? previous_color.saturation ?? 100, 0, 100);
               let level = within(brightness ?? leaving_effect ?? state.color_brightness ?? state.brightness ?? 254, 0, 254);
               data = hex(hue, 4) + hex(scale(saturation, 100, 1000), 4) + hex(scale(level, 254, 1000), 4);
               result += #{ color: #{ hue: hue, saturation: saturation }, brightness: level, color_brightness: level };
           } else {
               let settings = effect_input(message, previous);
               let speed = scale(settings.speed, 100, 64);
               // Effect ID and RGB channels are hexadecimal; speed is DECIMAL ASCII.
               let colors = active_colors(settings.slots).map(|c| rgb_hex(c).sub_string(1));
               let speed_text = js_string(speed);
               while speed_text.len() < 2 { speed_text = "0" + speed_text; }
               data = hex(position(effects(), settings.effect), 2) + speed_text + join(colors, "");
               settings.speed = scale(speed, 64, 100);
               result += effect_state(settings);
               if brightness != () { result.brightness = within(brightness, 0, 254); }
           }
           let level = if mode == "white" && result.white_brightness != () { scale(result.white_brightness, 254, 1000) } else { () };
           let data_point = if mode == "color" { 5 } else { 6 };
           remember(meta, result);
           let own = json_stringify(store_get(meta, "hg06467State"));
           let sends = [[2, tuya::DP_ENUM, position(modes(), mode)]];
           if level != () { sends.push([3, tuya::DP_VALUE, level]); }
           if data != () { sends.push([data_point, tuya::DP_STRING, data]); }
           // Commands can finish out of order (stored settings return at once), so publish the
           // latest state.
           #{ actions: send(meta, sends, own), state: result + recent_state(meta) }
       } }
}

// `buffer.toString("ascii")`: Node unsets the high bit of each byte
fn ascii(buffer) { buffer.map(|b| b & 0x7f).to_latin1() }

fn from_light() {
    #{ cluster: "manuSpecificTuya", types: ["commandDataResponse", "commandDataReport"],
       convert: |msg, meta| {
           let result = #{};
           let reported = ();
           let sent = store_get(meta, "hg06467Sent", #{});
           for dp_value in msg.data.dpValues {
               let dp = dp_value.dp;
               let buffer = dp_value.data;
               let text = ascii(buffer);
               // A response echoing a superseded write is skipped. The string's own changes (e.g.
               // the button) arrive as reports.
               let value = if dp == 2 { `${buffer[0]}` } else if dp == 3 { `${buffer.read_uint32_be(0)}` } else { text.to_lower() };
               if msg.type == "commandDataResponse" && dp != 1 && sent[`${dp}`] != value { continue; }
               if dp == 1 {
                   // The button switches the string with this DP only, without a genOnOff report.
                   result.state = if buffer[0] != 0 { "ON" } else { "OFF" };
               } else if dp == 2 && modes().get(buffer[0]) != () {
                   result.light_mode = modes()[buffer[0]];
               } else if dp == 3 {
                   result.white_brightness = scale(buffer.read_uint32_be(0), 1000, 254);
               } else if dp == 5 {
                   let part = |offset| js_parse_int(text.sub_string(offset, 4), 16);
                   result.color = #{ hue: part.call(0) % 360, saturation: part.call(4) / 10 };
                   result.color_brightness = scale(part.call(8), 1000, 254);
               } else if dp == 6 {
                   let colors = [];
                   let i = 4;
                   while i + 6 <= text.len() {
                       colors.push(parse_hex(`#${text.sub_string(i, 6)}`));
                       i += 6;
                   }
                   let speed = js_parse_int(text.sub_string(2, 2), 10);
                   let index = js_parse_int(text.sub_string(0, 2), 16);
                   let effect = if index >= 0 { effects().get(index.to_int()) } else { () };
                   reported = #{ effect: effect, speed: scale(speed, 64, 100), colors: colors };
               }
           }
           // Build on the state just computed by SETs: Z2M may not have published it yet (or at all).
           let state = meta.state + recent_state(meta);
           let mode = result.light_mode ?? state.light_mode;
           let cached = if reported != () { cached_effect(state) } else { () };
           // Outside effect mode the stored settings are newer than the string's: e.g. a speed kept
           // for the next effect, a late echo, or the older palette reported after a power cycle.
           if reported != () && (cached == () || mode == () || mode == "effect") {
               // Reporting the palette that was sent keeps the switched-off positions; any other
               // palette fills positions 1..n.
               let reported_palette = join(reported.colors.map(|c| rgb_hex(c)), ",");
               let slots = if cached != () && join(active_colors(cached.slots).map(|c| rgb_hex(c)), ",") == reported_palette { cached.slots }
                           else { fill_slots(reported.colors, if cached != () { cached.slots } else { () }) };
               result += effect_state(#{ effect: reported.effect, speed: reported.speed, slots: slots });
           }
           if result.is_empty() { return result; }
           if mode != () { result.color_mode = if mode == "white" { "white" } else { "hs" }; }
           let brightness = if mode == "white" { result.white_brightness ?? state.white_brightness }
                            else if mode == "color" { result.color_brightness ?? state.color_brightness } else { () };
           if brightness != () { result.brightness = brightness; }
           result
       } }
}

// meta.overrideHaDiscoveryPayload
fn ha_discovery(payload, options) {
    if payload.schema == "json" && payload.brightness != () && payload.brightness != false {
        payload.supported_color_modes = ["hs", "white"];
        payload.white_scale = 254;
        payload.transition = false;
    }
    let topic = payload.command_topic;
    let key = ();
    if type_of(topic) == "string" {
        for k in palette_keys() { if topic.ends_with(`/set/${k}`) { key = k; } }
    }
    let type_ = if key == () { () } else {
        let ha = if type_of(options.homeassistant) == "map" { options.homeassistant[key] } else { () };
        (if type_of(ha) == "map" { ha.type } else { () }) ?? "light"
    };
    if key != () && type_ == "light" {
        let read_color = `{% set c = value_json.get('${key}') or '#000000' %}`;
        // Reuse the HEX command and state fields through HA's native RGB light editor.
        payload.remove("value_template");
        payload.remove("pattern");
        payload.remove("min");
        payload.remove("max");
        payload.schema = "basic";
        payload.rgb_command_topic = payload.command_topic;
        payload.rgb_state_topic = payload.state_topic;
        payload.rgb_command_template = "{{ '#%02x%02x%02x' | format(red, green, blue) }}";
        payload.rgb_value_template = `${read_color}{{ c[1:3] | int(0, 16) }},{{ c[3:5] | int(0, 16) }},{{ c[5:7] | int(0, 16) }}`;
        // HA's default on_command_type ("last") sends ON after an RGB edit, or alone for a plain
        // turn on. ON/OFF switch the position; it keeps its color while off.
        payload.payload_on = "ON";
        payload.payload_off = "OFF";
        payload.state_value_template = `{{ 'ON' if ${key.sub_string(key.len() - 1)} in value_json.get('effect_colors_on', []) else 'OFF' }}`;
        payload.optimistic = false;
        payload.icon = "mdi:palette";
    } else if key != () {
        payload.pattern = "^#[0-9a-fA-F]{6}$";
        payload.min = 7;
        payload.max = 7;
    }
    payload
}

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_s8gkrkxk" },
    ],
    model: "HG06467",
    vendor: "Lidl",
    description: "Melinera smart LED string lights",

    extend: [
        extend(#{
            override_ha_discovery_payload: |payload, options| ha_discovery(payload, options),
            from_zigbee: [fz::on_off(), from_light()],
            to_zigbee: [tz::on_off(), to_light()],
            exposes: [
                e::light().with_brightness().with_color(["hs"]).set_access("brightness", access::STATE_SET).set_access("color_hs", access::STATE_SET)
                    .set_description("brightness", "Brightness in white/color mode. In effect mode it is kept for leaving the effect."),
                e::enum_("light_mode", access::STATE_SET, modes()).with_description("White light, static color, or animated effect"),
                e::enum_("effect_name", access::STATE_SET, effects()).with_label("Effect").with_description("Select a built-in effect and enter effect mode. Retains speed and palette."),
                // Z2M discovers effect_speed as a config entity next to the palette; keep it enabled.
                e::numeric("effect_speed", access::STATE_SET).with_value_min(0).with_value_max(100).with_value_step(1)
                    .with_homeassistant(#{ enabledByDefault: true })
                    .with_description("Animation speed (device resolution: 0..64). Outside effect mode it is kept for the next effect."),
                // The name selects Z2M's native RGB palette editor. SET-only avoids an extra
                // read-only HA sensor; state is still supplied for the frontend.
                e::list("gradient", access::SET, e::text("color", access::SET)).with_length_min(1).with_length_max(6)
                    .with_label("Effect palette")
                    .with_description("Effect colors for positions 1..N; later positions are switched off. Applying enters effect mode."),
            ] + palette_keys().map(|key| e::text(key, access::STATE_SET)
                    // Config entities are excluded from area/device targets and voice assistants.
                    .with_homeassistant(#{ type: "light", entityCategory: "config" })
                    .with_description("Palette color as #RRGGBB, or ON/OFF to include it in the effect")),
        }),
    ],
});
