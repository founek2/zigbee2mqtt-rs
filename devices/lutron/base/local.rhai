// Converters local to herdsman's src/devices/lutron.ts (`fzLocal`) that several definitions
// share. Scripts use them with `import "local";` as `local::fz_custom_command_move_to_level()`.

// fzLocal.custom_command_move_to_level: fz.command_move_to_level with a missing level (null, NaN
// in herdsman) as 255 (zigbee2mqtt issue 28450)
fn fz_custom_command_move_to_level() {
    #{ cluster: "genLevelCtrl", types: ["commandMoveToLevel", "commandMoveToLevelWithOnOff"],
       options: [e::simulated_brightness()],
       convert: |msg, meta| {
           if type_of(msg.data.level) != "i64" { msg.data.level = 255; }
           fz::command_move_to_level().convert(msg, meta)
       } }
}
