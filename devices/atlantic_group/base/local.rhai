// Converters local to herdsman's src/devices/atlantic.ts (`tzLocal`). Scripts use them with
// `import "local";` as `local::tz_preset()`.

const ATLANTIC_GROUP = 4699;

// a manufacturer specific attribute of Atlantic
fn atlantic_write(cluster, attribute, data_type, value) {
    zcl::write(cluster, attribute, data_type, value, #{ manufacturer_code: global::ATLANTIC_GROUP })
}

// `utils.validateValue(value, allowed)`
fn validate_value(value, allowed) {
    if !allowed.contains(value) {
        let list = "";
        for (a, i) in allowed { if i > 0 { list += ","; } list += a; }
        throw `'${value}' not allowed, choose between: ${list}`;
    }
}

// hvacFanCtrl 0x1000 (boolean); node's `assert(typeof value === "bool")`
fn tz_quiet_fan() {
    #{ key: ["quiet_fan"],
       convert_set: |key, value, meta| {
           if type_of(value) != "bool" {
               throw "The expression evaluated to a falsy value:\n\n  (typeof value === \"boolean\")\n";
           }
           #{ actions: [atlantic_write("hvacFanCtrl", 4096, "bool", if value { 1 } else { 0 })], state: #{ quiet_fan: value } }
       } }
}

// hvacThermostat 0x4273 (enum8): quarter_open 1 .. fully_open 4
fn tz_ac_louver_position() {
    #{ key: ["ac_louver_position"],
       convert_set: |key, value, meta| {
           assert_string(value, "ac_louver_position");
           let positions = ["quarter_open", "half_open", "three_quarters_open", "fully_open"];
           validate_value(value, positions);
           let index = positions.index_of(value.to_lower()) + 1;
           #{ actions: [atlantic_write("hvacThermostat", 17011, "enum8", index)], state: #{ ac_louver_position: value } }
       } }
}

// activity 0x4275 (enum8), eco through programingOperMode (4), boost 0x4270 (boolean)
fn tz_preset() {
    #{ key: ["preset"],
       convert_set: |key, value, meta| {
           assert_string(value, "preset");
           let value = value.to_lower();
           validate_value(value, ["activity", "boost", "eco", "none"]);
           #{ actions: [
                atlantic_write("hvacThermostat", 17013, "enum8", if value == "activity" { 1 } else { 0 }),
                zcl::write("hvacThermostat", "programingOperMode", "bitmap8", if value == "eco" { 4 } else { 0 }),
                atlantic_write("hvacThermostat", 17008, "bool", if value == "boost" { 1 } else { 0 }),
              ], state: #{ preset: value } }
       } }
}

// hvacThermostat 0x4274 (boolean)
fn tz_swing_mode() {
    #{ key: ["swing_mode"],
       convert_set: |key, value, meta| {
           assert_string(value, "swing_mode");
           let value = value.to_lower();
           validate_value(value, ["on", "off"]);
           #{ actions: [atlantic_write("hvacThermostat", 17012, "bool", if value == "on" { 1 } else { 0 })], state: #{ swing_mode: value } }
       } }
}
