// Datapoint value converters local to herdsman's src/devices/makegood.ts that the MakeGood /
// Sparkelec TS0601 range shares. Scripts use them with `import "local";` as
// `[7, "countdown_l1", local::countdown()]`.

// countdownConverter: the device reports `false` rather than 0 when a countdown is idle
fn countdown() {
    #{ from: |v, meta| if v == () || v == false { 0 } else { js_number(v) }, to: |v, meta| js_number(v) }
}

// energyConverter: DP 20 reports the increment since the last report; the total is kept in the
// state (positive increments only)
fn energy() {
    #{ from: |v, meta| {
           let p = meta.state.energy;
           let previous = js_number(p);
           if previous.is_nan() || p == () { previous = 0.0; }
           if v == () { return previous; }
           let increment = v / 1000.0;
           if increment > 0.0 { precision_round(previous + increment, 3) } else { previous }
       },
       to: "raw" }
}

// backlightColorConverter(channelCount): DP 107, a mode byte and 10 bytes per channel (on / off
// brightness, hue and saturation); a write merges into the current state over the defaults
fn backlight_color(count) {
    #{ from: |v, meta| {
           if type_of(v) != "array" || v.len() != 1 + count * 10 { return (); }
           let result = #{ mode: if v[0] == 1 { "multi" } else { "single" } };
           for i in 0..count {
               let o = 1 + i * 10;
               result[`socket${i + 1}`] = #{
                   on_brightness: v[o], on_hue: v.read_uint16_be(o + 1), on_saturation: v.read_uint16_be(o + 3),
                   off_brightness: v[o + 5], off_hue: v.read_uint16_be(o + 6), off_saturation: v.read_uint16_be(o + 8),
               };
           }
           result
       },
       to: |v, meta| {
           let config = v;
           if type_of(v) == "string" {
               try { config = parse_json(v); } catch { throw "backlight_color must contain valid JSON"; }
           }
           if type_of(config) != "map" { throw "backlight_color must be an object"; }
           let current = if type_of(meta.state.backlight_color) == "map" { meta.state.backlight_color } else { #{} };
           let mode = if config.mode != () { config.mode } else if current.mode != () { current.mode } else { "single" };
           let clamp = |value, low, high| {
               let n = js_number(value);
               if n.is_nan() || n.is_infinite() { low } else { max(low, min(high, math_round(n).to_int())) }
           };
           let buf = buffer::alloc(1 + count * 10);
           buf[0] = if mode == "multi" { 1 } else { 0 };
           for i in 0..count {
               let name = `socket${i + 1}`;
               let channel = #{ on_brightness: 100, on_hue: 0, on_saturation: 1000, off_brightness: 10, off_hue: 240, off_saturation: 1000 };
               if type_of(current[name]) == "map" { channel += current[name]; }
               if type_of(config[name]) == "map" { channel += config[name]; }
               let o = 1 + i * 10;
               buf[o] = clamp.call(channel.on_brightness, 0, 100);
               buf.write_uint16_be(clamp.call(channel.on_hue, 0, 359), o + 1);
               buf.write_uint16_be(clamp.call(channel.on_saturation, 0, 1000), o + 3);
               buf[o + 5] = clamp.call(channel.off_brightness, 0, 100);
               buf.write_uint16_be(clamp.call(channel.off_hue, 0, 359), o + 6);
               buf.write_uint16_be(clamp.call(channel.off_saturation, 0, 1000), o + 8);
           }
           buf
       } }
}
