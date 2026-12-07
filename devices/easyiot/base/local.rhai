// Converters local to herdsman's src/devices/easyiot.ts (`fzLocal`) that several definitions
// share. Scripts use them with `import "local";` as `local::fz_easyiot_action()`.

// fzLocal.easyiot_action: toggle is `single`, on `double`, off `long`, after the button (the
// endpoint): `1_single`
fn fz_easyiot_action() {
    #{ cluster: "genOnOff", types: ["commandOn", "commandOff", "commandToggle"],
       convert: |msg, meta| {
           let press = switch msg.type { "commandToggle" => "single", "commandOn" => "double", "commandOff" => "long" };
           let buttons = switch meta.model { "ZB-WB01" => 1, "ZB-WB02" => 2, "ZB-WB03" => 3, "ZB-WB08" => 8, _ => 0 };
           let button = if buttons == 0 { "" }
               else if msg.endpoint >= 1 && msg.endpoint <= buttons { `${msg.endpoint}_` }
               else { "undefined_" };
           #{ action: `${button}${press}` }
       } }
}
