// Perenio PEHPL0X — Power link
// Port of the zigbee-herdsman-converters definition (src/devices/perenio.ts, "PEHPL0X").

device(#{
    zigbee_model: ["PEHPL0X"],
    model: "PEHPL0X",
    vendor: "Perenio",
    description: "Power link",
    ota: true,

    exposes: [
        e::switch_(),
        e::enum_("default_on_off_state", access::ALL, ["on", "off", "previous"]),
        e::numeric("rms_voltage", access::STATE).with_unit("V").with_description("RMS voltage"),
        e::numeric("active_power", access::STATE).with_unit("W").with_description("Active power"),
        e::numeric("consumed_energy", access::STATE).with_unit("Wh").with_description("Consumed energy"),
        e::binary("alarm_voltage_min", access::ALL, true, false).with_description("Indicates if the alarm is triggered on the voltage drop below the limit, allows to reset alarms"),
        e::binary("alarm_voltage_max", access::ALL, true, false).with_description("Indicates if the alarm is triggered on the voltage rise above the limit, allows to reset alarms"),
        e::binary("alarm_power_max", access::ALL, true, false).with_description("Indicates if the alarm is triggered on the active power rise above the limit, allows to reset alarms"),
        e::binary("alarm_consumed_energy", access::ALL, true, false).with_description("Indicates if the alarm is triggered when the consumption energy limit is reached, allows to reset alarms"),
        e::numeric("voltage_min", access::ALL).with_description("Minimum allowable voltage limit for alarms.").with_value_min(0).with_value_max(253),
        e::numeric("voltage_max", access::ALL).with_description("Maximum allowable voltage limit for alarms.").with_value_min(0).with_value_max(253),
        e::numeric("power_max", access::ALL).with_description("Maximum allowable power limit for alarms.").with_value_min(0).with_value_max(65534),
        e::numeric("consumed_energy_limit", access::ALL).with_description("Limit of electric energy consumption in kW*h. 0 value represents no limit").with_value_min(0).with_value_max(65534),
        e::numeric("rssi", access::STATE).with_unit("dB").with_description("RSSI seen by the device").with_value_min(-128).with_value_max(127),
    ],

    from_zigbee: [
        fz::on_off(),
        #{ cluster: "perenioSpecific", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let d = msg.data;
               let result = #{};
               for pair in [["rmsCurrent", "rms_current"], ["rmsVoltage", "rms_voltage"], ["voltageMin", "voltage_min"], ["voltageMax", "voltage_max"],
                            ["activePower", "active_power"], ["powerMax", "power_max"], ["consumedEnergy", "consumed_energy"],
                            ["consumedEnergyLimit", "consumed_energy_limit"], ["rssi", "rssi"]] {
                   if d[pair[0]] != () { result[pair[1]] = d[pair[0]]; }
               }
               if d.defaultOnOffState != () {
                   result.default_on_off_state = switch d.defaultOnOffState { 0 => "off", 1 => "on", 2 => "previous", _ => () };
               }
               let alarms = d.alarms;
               if alarms != () {
                   if alarms == 0 {
                       result.alarm_voltage_min = false;
                       result.alarm_voltage_max = false;
                       result.alarm_power_max = false;
                       result.alarm_consumed_energy = false;
                   } else {
                       if (alarms & 1) != 0 { result.alarm_voltage_min = true; }
                       if (alarms & 2) != 0 { result.alarm_voltage_max = true; }
                       if (alarms & 4) != 0 { result.alarm_power_max = true; }
                       if (alarms & 8) != 0 { result.alarm_consumed_energy = true; }
                   }
               }
               result
           } },
        fz::metering(),
    ],
    to_zigbee: [
        // on / off / toggle, refused (state OFF) while a voltage or power alarm is on
        #{ key: ["state", "on_time", "off_wait_time"],
           convert_set: |key, value, meta| {
               let message = meta.message;
               let state = if message.state != () { js_string(message.state).to_lower() } else { () };
               validate_value(state, ["toggle", "off", "on"]);
               let postfix = if meta.endpoint_name != () { `_${meta.endpoint_name}` } else { "" };
               let current = meta.state ?? #{};
               if js_truthy(current[`alarm_voltage_min${postfix}`]) || js_truthy(current[`alarm_voltage_max${postfix}`])
                   || js_truthy(current[`alarm_power_max${postfix}`]) {
                   return #{ state: #{ state: "OFF" } };
               }
               if state == "on" && (message.on_time != () || message.off_wait_time != ()) {
                   let on_time = message.on_time ?? 0;
                   let off_wait_time = message.off_wait_time ?? 0;
                   if !is_number(on_time) { throw "The on_time value must be a number!"; }
                   if !is_number(off_wait_time) { throw "The off_wait_time value must be a number!"; }
                   let payload = #{ ctrlbits: 0, ontime: math_round(on_time * 10), offwaittime: math_round(off_wait_time * 10) };
                   return [zcl::command("genOnOff", "onWithTimedOff", payload)];
               }
               let actions = [zcl::command("genOnOff", state, #{})];
               if state == "toggle" {
                   let now = current[`state${postfix}`];
                   return #{ actions: actions, state: if js_truthy(now) { #{ state: if now == "OFF" { "ON" } else { "OFF" } } } else { #{} } };
               }
               #{ actions: actions, state: #{ state: state.to_upper() } }
           },
           convert_get: |key, meta| [zcl::read("genOnOff", ["onOff"])] },
        #{ key: ["default_on_off_state"],
           convert_set: |key, value, meta| {
               assert_string(value, key);
               let v = switch value { "off" => 0, "on" => 1, "previous" => 2, _ => () };
               #{ actions: [zcl::write("perenioSpecific", 0, "uint8", v, #{ manufacturer_code: 123 })], state: #{ default_on_off_state: value } }
           },
           convert_get: |key, meta| [zcl::read("perenioSpecific", ["defaultOnOffState"])] },
        // any value resets all alarms
        #{ key: ["alarm_voltage_min", "alarm_voltage_max", "alarm_power_max", "alarm_consumed_energy"],
           convert_set: |key, value, meta| #{
               actions: [zcl::write("perenioSpecific", 1, "uint8", 0, #{ manufacturer_code: 123 })],
               state: #{ alarm_voltage_min: false, alarm_voltage_max: false, alarm_power_max: false, alarm_consumed_energy: false } },
           convert_get: |key, meta| [zcl::read("perenioSpecific", ["alarms"])] },
        #{ key: ["voltage_min", "voltage_max", "power_max", "consumed_energy_limit"],
           convert_set: |key, value, meta| {
               let id = switch key { "voltage_min" => 4, "voltage_max" => 5, "power_max" => 11, "consumed_energy_limit" => 15 };
               let state = #{};
               state[key] = value;
               #{ actions: [zcl::write("perenioSpecific", id, "uint16", value, #{ manufacturer_code: 123 })], state: state }
           },
           convert_get: |key, meta| {
               let attribute = switch key { "voltage_min" => "voltageMin", "voltage_max" => "voltageMax", "power_max" => "powerMax", "consumed_energy_limit" => "consumedEnergyLimit" };
               [zcl::read("perenioSpecific", [attribute])]
           } },
    ],

    extend: [
        custom_cluster("perenioSpecific", 64635, #{ "defaultOnOffState": #{ id: 0, type: 32, write: true }, "alarms": #{ id: 1, type: 24, write: true }, "rmsCurrent": #{ id: 2, type: 33 }, "rmsVoltage": #{ id: 3, type: 33 }, "voltageMin": #{ id: 4, type: 33, write: true }, "voltageMax": #{ id: 5, type: 33, write: true }, "activePower": #{ id: 10, type: 33 }, "powerMax": #{ id: 11, type: 33, write: true, min: 0, max: 65534 }, "consumedEnergy": #{ id: 14, type: 35 }, "consumedEnergyLimit": #{ id: 15, type: 33, write: true, min: 0, max: 65534 }, "rssi": #{ id: 24, type: 40 } }, #{ manufacturer_code: 123 }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("perenioSpecific", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 1, 3600, 0, #{ endpoint: 1 }),
        zcl::report("perenioSpecific", "activePower", 5, 60, 0, #{ endpoint: 1 }),
        zcl::report("perenioSpecific", "consumedEnergy", 5, 60, 0, #{ endpoint: 1 }),
        zcl::report("perenioSpecific", "rmsVoltage", 5, 5, 0, #{ endpoint: 1 }),
        zcl::read("perenioSpecific", ["defaultOnOffState", "alarms", "rmsCurrent", "rmsVoltage"], #{ endpoint: 1 }),
        zcl::read("perenioSpecific", ["voltageMin", "voltageMax", "powerMax", "consumedEnergyLimit"], #{ endpoint: 1 }),
    ],
});
