// Converters local to herdsman's src/devices/streda.ts (`tzLocal`) that several definitions
// share. Scripts use them with `import "local";` as `local::tz_doorbell()`.

// tzLocal.doorbell: switches the buzzer on (genOnOff on, endpoint 6); no state
fn tz_doorbell() {
    #{ key: ["doorbell"],
       convert_set: |key, value, meta| #{ actions: [zcl::command("genOnOff", "on", #{}, #{ endpoint: 6 })], state: #{} } }
}
