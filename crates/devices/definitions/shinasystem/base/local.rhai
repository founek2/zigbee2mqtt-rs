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

// fzLocal.sihas_people_cnt: the people count is the integer part of presentValue, the status
// its first decimal (0 idle, 1 in, 2 out); values above 80 are no count
fn fz_sihas_people_cnt() {
    #{ cluster: "genAnalogInput", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let value = precision_round(msg.data.presentValue, 1);
           let people = precision_round(msg.data.presentValue, 0);
           if value > 80 { return (); }
           // lookup[(value * 10) % 10]: a float key that isn't 0, 1 or 2 is undefined
           let digit = (value * 10.0) % 10.0;
           let status = if digit == 0.0 { "idle" } else if digit == 1.0 { "in" } else if digit == 2.0 { "out" } else { () };
           let result = #{ people: people };
           if status != () { result.status = status; }
           result
       } }
}

// tzLocal.sihas_set_people: the write goes to the first endpoint with genAnalogInput
fn tz_sihas_set_people() {
    #{ key: ["people"],
       convert_set: |key, value, meta| #{ actions: [zcl::write("genAnalogInput", [["presentValue", value]])] },
       convert_get: |key, meta| [zcl::read("genAnalogInput", ["presentValue"])] }
}
