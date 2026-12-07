// Converters local to herdsman's src/devices/shinasystem.ts (`fzLocal`) that several definitions
// share. Scripts use them with `import "local";` as `local::fz_sihas_action()`.

// fzLocal.sihas_action: toggle is `long`, on `double`, off `single`; models with several buttons
// put the endpoint first (`2_single`)
fn fz_sihas_action() {
    #{ cluster: "genOnOff", types: ["commandOn", "commandOff", "commandToggle"],
       convert: |msg, meta| {
           let press = switch msg.type { "commandToggle" => "long", "commandOn" => "double", "commandOff" => "single" };
           let buttons = switch meta.model {
               "SBM300ZB2" | "SBM300ZC2" => 2,
               "SBM300ZB3" | "SBM300ZC3" => 3,
               "SBM300ZB4" | "SBM300ZC4" | "MSM-300ZB" | "SQM300ZC4" => 4,
               _ => 0,
           };
           let button = if buttons == 0 { "" }
               else if msg.endpoint >= 1 && msg.endpoint <= buttons { `${msg.endpoint}_` }
               else { "undefined_" };
           #{ action: `${button}${press}` }
       } }
}
