// Control4 C4-SR260 — System remote
// Port of the zigbee-herdsman-converters definition (src/devices/control4.ts, "C4-SR260", the
// local extend `sr260()`).
// The SR260 keeps rejoining until its controller identity (attributes 8-10 on cluster 0x0001,
// profile 0xC25D, endpoint 2) is answered. It also expects it back on its periodic check-in.
// Key presses and battery arrive as ASCII text on endpoint 0xC5, e.g. "0t422c sa c4.zr.bb 02 0000 0000".
// The reads are answered by `control4::sr260_identity()` (herdsman's `customReadResponse`,
// installed on `start`).

// SR260 keys, indexed by the key code in its "c4.zr.bb/bh/be <code>" text frames
fn keys() {
    ["room_off", "watch", "control4", "listen", "list", "custom_1", "custom_2", "custom_3", "guide",
     "page_up", "page_down", "prev", "volume_up", "up", "channel_up", "left", "select", "right",
     "volume_down", "down", "channel_down", "mute", "info", "menu", "cancel", "rewind", "dvr",
     "fast_forward", "skip_back", "play", "skip_forward", "record", "pause", "stop", "red", "green",
     "yellow", "blue", "1", "2", "3", "4", "5", "6", "7", "8", "9", "star", "0", "pound"]
}

// in herdsman's order (a Rhai map would sort its keys)
fn gestures() {
    [["c4.zr.bb", "press"], ["c4.zr.bh", "hold"], ["c4.zr.be", "release"]]
}

// `text.trim().split(/\s+/)`
fn words(text) {
    let words = [];
    let word = "";
    for c in text {
        if c == ' ' || c == '\t' || c == '\n' || c == '\r' || c == '\x0b' || c == '\x0c' {
            if word != "" { words.push(word); word = ""; }
        } else {
            word += c;
        }
    }
    if word != "" { words.push(word); }
    if words.is_empty() { words.push(""); }
    words
}

fn identity(meta) {
    [[8, "uint16", 0], [9, "ieee", meta.device.meta.c4Coordinator], [10, "uint8", 2]]
}

device(#{
    // No genBasic: zigbee-herdsman's Control4 interview quirk sets the modelID
    fingerprint: [#{ model_id: "C4-Zigbee", type: "EndDevice" }],
    model: "C4-SR260",
    vendor: "Control4",
    description: "System remote",

    exposes: [
        e::battery(),
        e::action(keys().reduce(|all, k| all + gestures().map(|g| `${k}_${g[1]}`), []) + ["wake"]),
    ],

    from_zigbee: [
        #{ cluster: "genPowerCfg", types: ["raw"],
           convert: |msg, meta| {
               if msg.endpoint != 0xc5 { return (); }
               let w = words(msg.data.raw.to_latin1());
               let verb = if w.len() > 1 { w[1] } else { () };
               let command = if w.len() > 2 { w[2] } else { () };
               let arg = if w.len() > 3 { w[3] } else { () };
               if verb != "sa" { return (); }
               // NaN for a missing or non-hex code
               let n = js_parse_int(if arg == () { "" } else { arg }, 16);
               let key = if n >= 0.0 && n < keys().len().to_float() { keys()[n.to_int()] } else { () };
               let gesture = gestures().find(|g| g[0] == command);
               if gesture != () && key != () { return #{ action: `${key}_${gesture[1]}` }; }
               if command == "c4.zr.mot" { return #{ action: "wake" }; }
               if command == "c4.zr.bl" && n <= 100 { return #{ battery: n.to_int() }; }
               ()
           } },
    ],
    responders: [
        #{ cluster: "genPowerCfg", types: ["attributeReport"],
           respond: |msg, meta| {
               if msg.endpoint != 2 || !("7" in msg.data) { return []; }
               [zcl::optional(zcl::send_report("genPowerCfg", identity(meta),
                   #{ endpoint: 2, profile: 0xc25d, src_endpoint: 2, disable_default_response: true }))]
           } },
    ],

    configure: [
        zcl::computed(|meta| [zcl::set_device_meta("c4Coordinator", meta.coordinator)]),
    ],

    extend: [control4::sr260_identity()],
});
