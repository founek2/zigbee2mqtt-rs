// Converters local to herdsman's src/devices/heiman.ts (`fzLocal`) that several definitions
// share. Scripts use them with `import "local";` as `local::fz_heiman_doorbell_button()`.

// fzLocal.heiman_doorbell_button: `pressed` for zone status 32768 / 32772, tamper (bit 2) and
// battery low (bit 3)
fn fz_heiman_doorbell_button() {
    #{ cluster: "ssIasZone", types: ["commandStatusChangeNotification"],
       convert: |msg, meta| {
           if already_processed(msg, meta) { return (); }
           let z = msg.data.zonestatus;
           let result = #{ tamper: (z & (1 << 2)) > 0, battery_low: (z & (1 << 3)) > 0 };
           if z == 32768 || z == 32772 { result.action = "pressed"; }
           result
       } }
}
