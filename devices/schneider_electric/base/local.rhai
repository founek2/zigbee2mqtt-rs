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

// schneiderElectricExtend.dimmingMode(): the ballast's dimmer mode (manufacturer specific
// wiserControlMode), read at configure on every endpoint with lightingBallastCfg
fn dimming_mode() {
    [
        enum_lookup(#{ name: "dimmer_mode", lookup: [["Auto", 0], ["RL-LED", 3]], cluster: "lightingBallastCfg", attribute: "wiserControlMode",
            description: "Auto detects the correct mode for the ballast. RL-LED may have improved dimming quality for LEDs.",
            entity_category: "config", manufacturer_code: 4190 }),
        extend(#{ configure: [zcl::setup_reading("lightingBallastCfg", ["wiserControlMode"], #{ manufacturer_code: 4190 })] }),
    ]
}

// schneiderElectricExtend.occupancyConfiguration(): the occupancy sensitivity and the ambience
// light threshold of the custom cluster occupancyConfiguration, whose lux scale is logarithmic
// (`10 ** ((value - 1) / 10000)`); only the threshold is read at configure (no reporting)
fn occupancy_configuration() {
    [
        enum_lookup(#{ name: "occupancy_sensitivity", lookup: [["Low", 50], ["Medium", 75], ["High", 100]], cluster: "msOccupancySensing",
            attribute: #{ id: 0xe003, type: 32 }, manufacturer_code: 4190,
            description: "Sensitivity of the occupancy sensor", entity_category: "config" }),
        without_configure(without_from_zigbee(without_to_zigbee(
            numeric(#{ name: "ambience_light_threshold", cluster: "occupancyConfiguration", attribute: "ambienceLightThreshold",
                description: "Threshold above which occupancy will not trigger the light switch.", unit: "lx",
                entity_category: "config", value_min: 1, value_max: 2000 })))),
        extend(#{
            from_zigbee: [#{ cluster: "occupancyConfiguration", types: ["attributeReport", "readResponse"],
                convert: |msg, meta| {
                    let v = msg.data.ambienceLightThreshold;
                    if v == () { return (); }
                    #{ ambience_light_threshold: precision_round(10.0 ** ((v - 1) / 10000.0), 0) }
                } }],
            to_zigbee: [#{ key: ["ambience_light_threshold"],
                convert_set: |key, value, meta| {
                    assert_number(value, key);
                    let raw = precision_round(10000.0 * log(value.to_float()) + 1.0, 0);
                    #{ actions: [zcl::write("occupancyConfiguration", "ambienceLightThreshold", "uint16", raw)], state: #{ ambience_light_threshold: value } }
                },
                convert_get: |key, meta| [zcl::read("occupancyConfiguration", ["ambienceLightThreshold"])] }],
            configure: [zcl::setup_reading("occupancyConfiguration", ["ambienceLightThreshold"])],
        }),
    ]
}

// utils.mapNumberRange(value, fromLow, fromHigh, toLow, toHigh) (precision 0)
fn map_number_range(value, from_low, from_high, to_low, to_high) {
    precision_round(to_low + ((value - from_low) * (to_high - to_low)) / (from_high - from_low), 0)
}

// schneiderElectricExtend.visaWiserCurtain(endpointNames): curtain position and transition time
// through genLevelCtrl, open / close / stop through genOnOff and genLevelCtrl; a report without
// one of the two attributes publishes it as NaN (null)
fn visa_wiser_curtain(endpoint_names) {
    let exposes = [];
    for name in endpoint_names {
        exposes.push(e::cover_position().with_description("State of the curtain").with_endpoint(name));
    }
    for name in endpoint_names {
        exposes.push(e::numeric("transition", access::ALL).with_value_min(0).with_value_max(300).with_unit("s")
            .with_description("Transition time in seconds").with_endpoint(name));
    }
    extend(#{
        exposes: exposes,
        from_zigbee: [#{ cluster: "genLevelCtrl", types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                let time = msg.data.onOffTransitionTime;
                let level = msg.data.currentLevel;
                let result = #{};
                result[postfix_with_endpoint_name("transition", msg, meta)] = if time == () { () } else { time / 10.0 };
                result[postfix_with_endpoint_name("position", msg, meta)] = if level == () { () } else { map_number_range(level, 0, 255, 0, 100) };
                result
            } }],
        to_zigbee: [
            #{ key: ["transition", "position"],
               convert_get: |key, meta| [zcl::read("genLevelCtrl", ["onOffTransitionTime", "currentLevel"])],
               convert_set: |key, value, meta| {
                   if key == "transition" {
                       [zcl::write("genLevelCtrl", "onOffTransitionTime", "uint16", value * 10)]
                   } else {
                       [zcl::command("genLevelCtrl", "moveToLevelWithOnOff",
                           #{ level: map_number_range(value.to_float(), 0, 100, 0, 255), transtime: 0, optionsMask: 0, optionsOverride: 0 }, #{})]
                   }
               } },
            #{ key: ["state"],
               convert_set: |key, value, meta| {
                   switch value {
                       "OPEN" => [zcl::command("genOnOff", "on", #{}, #{})],
                       "CLOSE" => [zcl::command("genOnOff", "off", #{}, #{})],
                       "STOP" => [zcl::command("genLevelCtrl", "stop", #{ optionsMask: 0, optionsOverride: 0 }, #{})],
                       _ => [],
                   }
               } },
        ],
    })
}

// schneiderElectricExtend.visaKeyEventNotification(key): a report of keyNEventNotification is the
// action `scene_N` (the converter checks every key, whichever key the extend was made for)
fn visa_key_event_notification() {
    extend(#{
        from_zigbee: [#{ cluster: "visaConfiguration", types: ["attributeReport"],
            convert: |msg, meta| {
                for key in ["1", "2", "3", "4"] {
                    if `key${key}EventNotification` in msg.data { return #{ action: `scene_${key}` }; }
                }
            } }],
    })
}

// fzLocal.wiser_device_info: what Wiser devices report in wiserDeviceInfo ("ALG,..", "ADC,..",
// "UI,BoostUp", "MOT,..")
fn fz_wiser_device_info() {
    #{ cluster: "wiserDeviceInfo", types: ["attributeReport"],
       convert: |msg, meta| {
           let result = #{};
           let data = js_string(msg.data.deviceInfo).split(",");
           let rest = if data.len() > 1 { data.extract(1) } else { [] };
           let at = |i| if i < rest.len() { rest[i] } else { () };
           switch data[0] {
               "ALG" => {
                   result.ALG = rest.reduce(|s, v, i| if i == 0 { v } else { s + "," + v }, "");
                   result.occupied_heating_setpoint = js_parse_int(at.call(2)) / 10.0;
                   result.local_temperature = js_parse_int(at.call(3)) / 10.0;
                   result.pi_heating_demand = js_parse_int(at.call(9));
               }
               "ADC" => {
                   result.ADC = rest.reduce(|s, v, i| if i == 0 { v } else { s + "," + v }, "");
                   result.occupied_heating_setpoint = js_parse_int(at.call(5)) / 100.0;
                   result.local_temperature = js_parse_int(at.call(3)) / 10.0;
               }
               "UI" => {
                   result.boost = switch at.call(0) { "BoostUp" => "Up", "BoostDown" => "Down", _ => "None" };
               }
               "MOT" => {
                   let mot = at.call(0);
                   if mot != () { result.MOT = mot; }
               }
           }
           result
       } }
}

// tzLocal.wiser_keypad_lockout (S520619): the keypad lockout, cached as herdsman's
// saveClusterAttributeKeyValue does; a value outside the modes is written as given
fn tz_wiser_keypad_lockout() {
    #{ key: ["keypad_lockout"],
       convert_set: |key, value, meta| {
           let mode = switch value { "unlock" => 0, "lock1" => 1, "lock2" => 2, "lock3" => 3, "lock4" => 4, "lock5" => 5, _ => value };
           #{ actions: [zcl::write("hvacUserInterfaceCfg", "keypadLockout", "enum8", mode),
                        zcl::save_attributes("hvacUserInterfaceCfg", #{ keypadLockout: mode })],
              state: #{ keypad_lockout: value } }
       } }
}
