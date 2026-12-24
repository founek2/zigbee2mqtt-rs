// Centralite local converters (centralite.ts)

// fzLocal.d3310_humidity
fn fz_d3310_humidity() {
    #{ cluster: "manuSpecificCentraliteHumidity", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| #{ humidity: msg.data.measuredValue / 100.0 } }
}

// fzLocal.restorable_brightness: brightness 0 only comes with the state OFF and is ignored
fn fz_restorable_brightness() {
    #{ cluster: "genLevelCtrl", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           if msg.data.currentLevel == () { return (); }
           if js_number(msg.data.currentLevel) > 0 { #{ brightness: msg.data.currentLevel } } else { #{} }
       } }
}

// tzLocal.light_onoff_restorable_brightness: some devices reset brightness to 100% when turned
// on, so an "on" without brightness restores the brightness from the state
fn tz_light_onoff_restorable_brightness() {
    #{ key: ["state", "brightness", "brightness_percent"], options: [e::transition()],
       convert_set: |key, value, meta| {
           let m = meta;
           let state = if type_of(m.message.state) == "string" { m.message.state.to_lower() } else { () };
           let has_brightness = m.message.brightness != () || m.message.brightness_percent != ();
           let previous = m.state.brightness;
           if state == "on" && !has_brightness && is_number(previous) && previous > 0 {
               m.message.brightness = previous;
           }
           tz::light_onoff_brightness().convert_set(key, value, m)
       },
       convert_get: |key, meta| tz::light_onoff_brightness().convert_get(key, meta) }
}
