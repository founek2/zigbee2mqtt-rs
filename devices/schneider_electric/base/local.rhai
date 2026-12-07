// Converters local to herdsman's src/devices/schneider_electric.ts (`fzLocal`) that several
// definitions share. Scripts use them with `import "local";` as `local::fz_eko09738_metering()`.

// fzLocal.EKO09738_metering: fz.metering with the power in kW (the meter reports W)
fn fz_eko09738_metering() {
    #{ cluster: "seMetering", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let result = fz::metering().convert(msg, meta);
           if result != () && result.power != () {
               result.power /= 1000.0;
           }
           result
       } }
}

// fzLocal.wiser_lighting_ballast_configuration: fz.lighting_ballast_configuration plus the
// dimmer mode (constants.wiserDimmerControlMode)
fn fz_wiser_lighting_ballast_configuration() {
    #{ cluster: "lightingBallastCfg", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let result = fz::lighting_ballast_configuration().convert(msg, meta);
           if result != () && msg.data.wiserControlMode != () {
               let mode = switch msg.data.wiserControlMode { 0 => "auto", 1 => "rc", 2 => "rl", 3 => "rl_led" };
               if mode != () { result.dimmer_mode = mode; }
           }
           result
       } }
}

// tzLocal.wiser_dimmer_mode: writes the dimmer mode (manufacturer specific attribute
// wiserControlMode); a value outside the modes is written as given, like utils.getKey's fallback
fn tz_wiser_dimmer_mode() {
    #{ key: ["dimmer_mode"],
       convert_set: |key, value, meta| {
           let mode = switch value { "auto" => 0, "rc" => 1, "rl" => 2, "rl_led" => 3, _ => value };
           #{ actions: [zcl::write("lightingBallastCfg", "wiserControlMode", "enum8", mode, #{ manufacturer_code: 4190 })],
              state: #{ dimmer_mode: value } }
       },
       convert_get: |key, meta| [zcl::read("lightingBallastCfg", ["wiserControlMode"], #{ manufacturer_code: 4190 })] }
}
