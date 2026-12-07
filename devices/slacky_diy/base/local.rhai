// Modern extends local to herdsman's src/devices/slacky_diy.ts that several definitions share
// (`localActionExtend`, `energyResetExtend`, `electricityMeterExtend`, `electricityDeviceModel`,
// `waterPreset`, `air_extend`). Scripts use them with `import "local";` as
// `local::local_action(#{..})`, `local::energy_reset()`, ...

// localActionExtend({endpointNames, reporting, bind}): genMultistateInput presentValue as `action`
fn local_action(args) {
    let actions = ["hold", "single", "double", "triple", "quadruple", "quintuple", "release"];
    let names = args.endpoint_names;
    if names != () {
        let postfixed = [];
        for c in actions { for n in names { postfixed.push(c + "_" + n); } }
        actions = postfixed;
    }
    let lookup = #{ "0": "hold", "1": "single", "2": "double", "3": "triple", "4": "quadruple",
                    "5": "quintuple", "255": "release" };
    let result = [extend(#{
        exposes: [e::enum_("action", access::STATE, actions)],
        from_zigbee: [#{ cluster: "genMultistateInput", types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                if already_processed(msg, meta) { return (); }
                let value = msg.data.presentValue;
                if value == 300 { return #{ action: "N/A" }; }
                let action = lookup[`${value}`];
                if action == () { return (); }
                #{ action: postfix_with_endpoint_name(action, msg, meta) }
            } }],
    })];
    let binding = #{ cluster: "genMultistateInput", cluster_type: "input" };
    if names != () { binding.endpoint_names = names; }
    if args.reporting ?? true {
        let reporting = #{ cluster: "genMultistateInput", attribute: "presentValue",
                           config: #{ min: 10, max: 0, change: 1 }, access: "GET" };
        if names != () { reporting.endpoint_names = names; }
        result.push(bind_cluster(binding));
        result.push(extend(#{ configure: [zcl::setup_reporting(reporting)] }));
    } else if args.bind ?? true {
        result.push(bind_cluster(binding));
    }
    result
}
fn local_action() { local_action(#{}) }

// energyResetExtend.energyReset: the custom seMetering command resetEnergyMeters (0x80)
fn energy_reset() {
    extend(#{
        exposes: [e::enum_("energy_reset", access::SET, ["reset"]).with_description("Reset of accumulated energy")],
        to_zigbee: [#{ key: ["energy_reset"], convert_set: |key, value, meta| [zcl::command("seMetering", 0x80, [])] }],
    })
}

// A toZigbee that only reads `attribute` of seMetering (its convertSet does nothing)
fn metering_get(key, attribute) {
    #{ key: [key], convert_get: |k, meta| [zcl::read("seMetering", [attribute])], convert_set: |k, value, meta| [] }
}

// A toZigbee that writes `attribute` of seMetering and returns the state (`readAfterWriteTime` is
// only followed by a read when the converter has a convertGet, as zigbee2mqtt does)
fn metering_set(key, attribute, type_, read_back) {
    let tz = #{ key: [key],
        convert_set: |k, value, meta| {
            let state = #{};
            state[k] = value;
            let written = if type_ == "char_str" { value.to_string() } else { value };
            let actions = [zcl::write("seMetering", attribute, type_, written)];
            if read_back { actions.push(zcl::delayed(250, zcl::read("seMetering", [attribute]))); }
            #{ actions: actions, state: state }
        } };
    if read_back { tz.convert_get = |k, meta| [zcl::read("seMetering", [attribute])]; }
    tz
}

// A seMetering converter publishing `attribute` as `property`, through `f`
fn metering_fz(attribute, property, types, f) {
    #{ cluster: "seMetering", types: types,
       convert: |msg, meta| {
           let v = msg.data[attribute];
           if v == () { return #{}; }
           let result = #{};
           result[property] = f.call(v);
           result
       } }
}

// electricityMeterExtend.elMeter
fn el_meter() {
    let report = ["attributeReport", "readResponse"];
    let tiers = [];
    let tz = [];
    for i in 1..=4 {
        tiers.push(e::numeric(`energy_tier_${i}`, access::STATE_GET).with_unit("kWh").with_description(`Energy consumed at Tier ${i}`));
        tz.push(#{ key: [`energy_tier_${i}`], convert_get: |k, meta| [zcl::read("seMetering", [`currentTier${k.sub_string(12)}SummDelivered`])] });
    }
    tz += [metering_get("model_name", "deviceName"), metering_get("serial_number", "meterSerialNumber"),
           metering_get("date_release", "dateRelease"), metering_get("battery_life", "remainingBattLife"),
           metering_set("device_address_preset", "deviceAddress", "uint32", false),
           metering_set("device_password_preset", "devicePassword", "char_str", false),
           metering_set("device_measurement_preset", "readPeriod", "uint8", true)];
    let configure = [];
    for a in ["currentTier1SummDelivered", "currentTier2SummDelivered", "currentTier3SummDelivered",
              "currentTier4SummDelivered", "meterSerialNumber", "deviceName", "readPeriod", "deviceModel", "dateRelease"] {
        configure.push(zcl::read("seMetering", [a], #{ endpoint: 1 }));
    }
    configure += [zcl::read("seMetering", ["remainingBattLife", "status"], #{ endpoint: 1 }),
                  zcl::bind("seMetering", #{ endpoint: 1 })];
    for a in ["currentTier1SummDelivered", "currentTier2SummDelivered", "currentTier3SummDelivered",
              "currentTier4SummDelivered", "currentSummDelivered", "status", "remainingBattLife",
              "meterSerialNumber", "dateRelease", "deviceName"] {
        configure.push(zcl::report("seMetering", a, 0, 3600, 0, #{ endpoint: 1 }));
    }
    extend(#{
        exposes: tiers + [
            e::text("model_name", access::STATE_GET).with_description("Meter Model Name"),
            e::text("serial_number", access::STATE_GET).with_description("Meter Serial Number"),
            e::text("date_release", access::STATE_GET).with_description("Meter Date Release"),
            e::numeric("battery_life", access::STATE_GET).with_unit("%").with_description("Battery Life"),
            e::binary("tamper", access::STATE, true, false).with_description("Tamper"),
            e::binary("battery_low", access::STATE, true, false).with_description("Battery Low"),
            e::numeric("device_address_preset", access::STATE_SET).with_description("Device Address").with_value_min(1).with_value_max(99999999),
            e::text("device_password_preset", access::STATE_SET).with_description("Meter Password"),
            e::numeric("device_measurement_preset", access::ALL).with_description("Measurement Period").with_value_min(1).with_value_max(255),
        ],
        from_zigbee: [
            fz::metering(),
            metering_fz("deviceName", "model_name", report, |v| v.to_string()),
            metering_fz("meterSerialNumber", "serial_number", report, |v| v.to_string()),
            metering_fz("dateRelease", "date_release", report, |v| v.to_string()),
            #{ cluster: "seMetering", types: report,
               convert: |msg, meta| {
                   let s = msg.data.status;
                   if s == () { return #{}; }
                   #{ battery_low: (s & (1 << 1)) > 0, tamper: (s & (1 << 2)) > 0 }
               } },
            metering_fz("remainingBattLife", "battery_life", report, |v| v),
            metering_fz("readPeriod", "device_measurement_preset", ["readResponse"], |v| v),
        ],
        to_zigbee: tz,
        configure: configure,
    })
}

// electricityDeviceModel(args): m.enumLookup whose set also reads back the meter's divisors and
// multipliers
fn electricity_device_model(args) {
    let name = args.name;
    let lookup = args.lookup;
    let attribute = args.attribute;
    let tz = #{ key: [name],
        convert_set: |key, value, meta| {
            let raw = get_from_lookup(value, lookup);
            let state = #{};
            state[key] = value;
            #{ actions: [
                   zcl::write("seMetering", attribute, "enum8", raw),
                   zcl::read("seMetering", ["divisor", "multiplier"]),
                   zcl::read("haElectricalMeasurement", ["acPowerDivisor", "acPowerMultiplier"]),
                   zcl::read("haElectricalMeasurement", ["acCurrentDivisor", "acCurrentMultiplier"]),
                   zcl::read("haElectricalMeasurement", ["acVoltageDivisor", "acVoltageMultiplier"]),
               ], state: state }
        } };
    [without_to_zigbee(enum_lookup(args)), extend(#{ to_zigbee: [tz] })]
}

// waterPreset: hot / cold water and step presets written to seMetering of endpoint 3
fn water_preset() {
    let preset = |id, unit_max, min, description| e::numeric(id, access::SET).with_value_min(min).with_value_max(unit_max).with_value_step(1).with_unit("L").with_description(description);
    extend(#{
        exposes: [e::composite("preset", "preset", access::SET)
            .with_feature(preset.call("hot_water_preset", 99999999, 0, "Preset hot water"))
            .with_feature(preset.call("cold_water_preset", 99999999, 0, "Preset cold water"))
            .with_feature(preset.call("step_water_preset", 100, 1, "Preset step water"))],
        to_zigbee: [#{ key: ["preset"],
            convert_set: |key, value, meta| {
                let actions = [];
                for w in [["hot_water_preset", 61440, "uint32"], ["cold_water_preset", 61441, "uint32"],
                          ["step_water_preset", 61442, "uint16"]] {
                    let v = value[w[0]];
                    if v != () && v >= 0 {
                        let n = if type_of(v) == "f64" { v.to_int() } else { v };
                        actions.push(zcl::write("seMetering", w[1], w[2], n, #{ endpoint: 3 }));
                    }
                }
                actions
            } }],
    })
}

// air_extend.led_brightness
fn led_brightness() {
    extend(#{
        exposes: [e::numeric("brightness", access::ALL).with_value_min(0).with_value_max(255).with_description("LED brightness")],
        from_zigbee: [#{ cluster: "genLevelCtrl", types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                let v = msg.data.currentLevel;
                if v == () { #{} } else { #{ brightness: v } }
            } }],
        to_zigbee: [#{ key: ["brightness"],
            convert_set: |key, value, meta| #{
                actions: [zcl::command("genLevelCtrl", "moveToLevel", #{ level: value, transtime: 0, optionsMask: 0, optionsOverride: 0 })],
                state: #{ brightness: value } },
            convert_get: |key, meta| [zcl::read("genLevelCtrl", ["currentLevel"])] }],
    })
}

// air_extend.features_sensors: the actions of attribute 0xf009 of hvacUserInterfaceCfg
fn features_sensors() {
    let features = ["nothing", "co2_forced_calibration", "co2_factory_reset", "bind_reset", ""];
    extend(#{
        exposes: [e::composite("features_sensors", "features_sensors", access::SET)
            .with_feature(e::enum_("features", access::STATE_SET, features))],
        to_zigbee: [#{ key: ["features_sensors"],
            convert_set: |key, raw, meta| {
                let value = raw.features;
                if value == () { return []; }
                let index = get_from_lookup(value, [["nothing", 0], ["co2_forced_calibration", 1],
                                                    ["co2_factory_reset", 2], ["bind_reset", 3]]);
                if index < 1 || index > 3 { return []; }
                let state = #{};
                state[key] = value;
                #{ actions: [zcl::write("hvacUserInterfaceCfg", 0xf009, "enum8", index, #{ endpoint: 1 })], state: state }
            },
            convert_get: |key, meta| [zcl::read("hvacUserInterfaceCfg", [0xf009])] }],
    })
}
