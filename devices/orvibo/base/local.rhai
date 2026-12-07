// Converters local to herdsman's src/devices/orvibo.ts (`fzLocal`) that several definitions
// share. Scripts use them with `import "local";` as `local::fz_orvibo_raw_2()`.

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
