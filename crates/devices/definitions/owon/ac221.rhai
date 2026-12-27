// OWON AC221 — AC controller / IR blaster
// Port of the zigbee-herdsman-converters definition (src/devices/owon.ts, "AC221").

// The codes found, as the frame holds them: after the header (5 bytes) their count and the codes
// (uint16, little endian), as many as there are
fn pairing_result(frame) {
    if frame.len() < 6 { return #{ count: 0, codes_found: [] }; }
    let count = frame[5];
    let codes = [];
    let offset = 6;
    while codes.len() < count && offset + 1 < frame.len() {
        codes.push(frame[offset] + (frame[offset + 1] << 8));
        offset += 2;
    }
    #{ count: count, codes_found: codes }
}

fn parse_pairing_code(value) {
    if value == () { throw "pairing_code is required"; }
    let text = js_string(value);
    if is_number(value) { text = text.split(".")[0]; } else { text.trim(); }
    if text.is_empty() || text.to_chars().some(|c| c < '0' || c > '9') { throw `Invalid pairing_code "${text}", must be decimal number`; }
    let code = js_number(text);
    if code > 65535 { throw `Invalid pairing_code "${text}", must be between 0 and 65535`; }
    code
}

device(#{
    zigbee_model: ["AC221", "AC221_019E"],
    model: "AC221",
    vendor: "OWON",
    description: "AC controller / IR blaster",

    exposes: [
        e::enum_("one_key_pairing", access::SET, ["start", "end"]),
        e::text("one_key_pairing_status", access::STATE).with_description("Status of the last one key pairing request command."),
        e::text("one_key_pairing_result", access::STATE).with_description("Final result of one key pairing process (JSON string, device reported)."),
        e::numeric("pairing_code_current", access::STATE_GET).with_unit("").with_description("Currently set pairing code on the device (null if invalid)").with_value_min(0).with_value_max(65535),
        e::text("pairing_code", access::SET).with_description("Manually write pairing code to device  (decimal digits only, e.g. 123456)."),
        e::climate().with_system_mode(["off", "heat", "cool", "auto", "dry", "fan_only"], access::ALL, "Mode of this device").with_setpoint("occupied_heating_setpoint", 8, 30, 1, access::ALL).with_setpoint("occupied_cooling_setpoint", 8, 30, 1, access::ALL).with_local_temperature(access::STATE_GET, "Current temperature measured on the device"),
        e::fan().with_modes(["low", "medium", "high", "on", "auto"]),
    ],

    from_zigbee: [
        fz::fan(),
        fz::thermostat(),
        // fzLocal.owonAcOneKeyPairing: only OWON's frames (manufacturer code 0x113c)
        #{ cluster: "manuSpecificOwonAc", types: ["commandOneKeyPairingResponse", "commandOneKeyPairingResultUpdate"],
           convert: |msg, meta| {
               let frame = msg.frame;
               if frame == () || (frame[0] & 0x04) == 0 || frame[1] + (frame[2] << 8) != 0x113c { return #{}; }
               if msg.type == "commandOneKeyPairingResponse" {
                   let status = msg.data.receiveStatus;
                   return if status != () { #{ one_key_pairing_status: if status == 0 { "SUCCESS" } else { "FAILURE" } } } else { #{} };
               }
               #{ one_key_pairing_result: pairing_result(frame) }
           } },
        #{ cluster: "manuSpecificOwonAc", types: ["commandReadPairingCodeResponse"],
           convert: |msg, meta| {
               let code = msg.data.pairingCode;
               if code != () { #{ pairing_code_current: if code == 0xffff { () } else { code } } }
           } },
    ],
    to_zigbee: [
        tz::fan_mode(),
        tz::thermostat_system_mode(),
        tz::thermostat_occupied_heating_setpoint(),
        tz::thermostat_occupied_cooling_setpoint(),
        tz::thermostat_ac_louver_position(),
        tz::thermostat_local_temperature(),
        #{ key: ["one_key_pairing"],
           convert_set: |key, value, meta| {
               let action = js_string(value).to_lower();
               action.trim();
               let start = switch action {
                   "start" | "on" | "true" => 1,
                   "end" | "off" | "false" => 0,
                   _ => throw `Invalid value for one_key_pairing: expected "start"/"on"/"true" or "end"/"off"/"false", got "${js_string(value)}"`,
               };
               #{ actions: [zcl::command("manuSpecificOwonAc", "oneKeyPairingRequest", #{ oneKeyPairingStart: start }, #{ disable_default_response: true })],
                  state: #{ one_key_pairing_status: (), one_key_pairing_result: () } }
           } },
        #{ key: ["pairing_code"],
           convert_set: |key, value, meta| #{
               actions: [zcl::command("manuSpecificOwonAc", "writePairingCode", #{ pairingCode: parse_pairing_code(value) }, #{ disable_default_response: true })],
               state: #{ pairing_code: js_string(value) },
           } },
        #{ key: ["pairing_code_current"],
           convert_get: |key, meta| [zcl::command("manuSpecificOwonAc", "readPairingCodeRequest", #{}, #{ disable_default_response: true })] },
    ],

    extend: [
        custom_cluster("manuSpecificOwonAc", 65452, #{  }, #{ manufacturer_code: 4412, commands: #{ "oneKeyPairingRequest": #{ id: 82, parameters: [#{ "name": "oneKeyPairingStart", "type": 32 }] }, "writePairingCode": #{ id: 32, parameters: [#{ "name": "pairingCode", "type": 33 }] }, "readPairingCodeRequest": #{ id: 0, parameters: [] } }, commands_response: #{ "oneKeyPairingResponse": #{ id: 82, parameters: [#{ "name": "receiveStatus", "type": 32 }] }, "oneKeyPairingResultUpdate": #{ id: 128, parameters: [] }, "readPairingCodeResponse": #{ id: 0, parameters: [#{ "name": "pairingCode", "type": 33 }] } } }),
    ],

    configure: [
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::bind("hvacFanCtrl", #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "localTemp", 60, 600, 0.1, #{ endpoint: 1 }),
        reporting::thermostat_occupied_heating_setpoint(#{ endpoint: 1 }),
        reporting::thermostat_occupied_cooling_setpoint(#{ endpoint: 1 }),
        reporting::thermostat_system_mode(#{ endpoint: 1 }),
        reporting::fan_mode(#{ endpoint: 1 }),
    ],
});
