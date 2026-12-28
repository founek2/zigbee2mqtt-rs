// Onesti locks (onesti.ts fzLocal / tzLocal): what easyCodeTouch_v1, Nimly and NimlyCodePRO share.

// the sources of the last action (`last_lock_source`, ..)
fn sources() { ["zigbee", "keypad", "fingerprintsensor", "rfid", "unattributed", "self", "unknown"] }

// decodePinCode: ASCII digits (older Connect Modules), packed BCD (newer ones), else hex
fn decode_pin_code(bytes, min_pin_length) {
    let end = bytes.len();
    while end > 0 && bytes[end - 1] == 0 { end -= 1; }
    let data = bytes.extract(0, end);
    if data.is_empty() { return ""; }
    if data.len() >= min_pin_length && data.all(|b| b >= 0x30 && b <= 0x39) {
        return data.reduce(|s, b| s + (b - 0x30).to_string(), "");
    }
    let digits = "";
    for byte in data {
        let high = byte >> 4;
        let low = byte & 0x0f;
        if high > 9 || low > 9 {
            log_debug(`PIN code ${data.len()} bytes long is neither ASCII digits nor BCD, reporting it as hex`);
            return data.to_hex();
        }
        digits += `${high}${low}`;
    }
    digits
}

// the last action of attribute 256: source octet, action octet, 16 bit user
fn lock_action(value) {
    let hex = js_string(value, 16).pad_start(8, "0");
    let source = switch hex.sub_string(0, 2) {
        "00" => "zigbee",
        "02" => "keypad",
        "03" => "fingerprintsensor",
        "04" => "rfid",
        // NimlyCodePRO and NimlyPRO24 send 05 for Zigbee commands, auto relock and the interior
        // keypad alike, always with user 0; the payload cannot tell them apart
        "05" => "unattributed",
        "0a" => "self",
        _ => "unknown",
    };
    let user = parse_int(hex.sub_string(4, 4), 16);
    let result = #{};
    let action = hex.sub_string(2, 2);
    if action == "01" {
        result.last_lock_user = `${user}`;
        result.last_lock_source = source;
        result.action = "lock";
    } else if action == "02" {
        result.last_unlock_user = `${user}`;
        result.last_unlock_source = source;
        result.action = "unlock";
    } else {
        return result;
    }
    result.action_user = user;
    result.action_source_name = source;
    result
}

// fzLocal.nimly_pro_lock_actions: the last used PIN code, the last action, the relock time and
// the lock's PIN code capabilities
fn fz_lock_actions() {
    #{ cluster: "closuresDoorLock", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
        let result = #{};
        let data = msg.data["257"];
        if data != () {
            let reported = msg.data.minPinLen ?? meta.state.min_pin_length;
            let min = if is_number(reported) && reported > 0 { reported } else { 4 };
            result.last_used_pin_code = switch type_of(data) {
                "array" => decode_pin_code(data, min),
                "string" => { data.trim(); data }
                _ => js_string(data),
            };
        }
        if msg.data["256"] != () { result += lock_action(msg.data["256"]); }
        if msg.data.contains("autoRelockTime") { result.auto_relock_time = msg.data.autoRelockTime; }
        if msg.data.numOfPinUsersSupported != () { result.num_pin_users = msg.data.numOfPinUsersSupported; }
        if msg.data.minPinLen != () { result.min_pin_length = msg.data.minPinLen; }
        if msg.data.maxPinLen != () { result.max_pin_length = msg.data.maxPinLen; }
        if result.is_empty() { () } else { result }
    } }
}

// fzLocal.easycodetouch_action: constants.easyCodeTouchActions by source (byte 3) and event code
// (byte 4) of the raw frame
fn fz_easycodetouch_action() {
    #{ cluster: "closuresDoorLock", types: ["raw"], convert: |msg, meta| {
        let raw = msg.data.raw;
        let value = switch (raw.byte(3) << 8) | raw.byte(4) {
            0 => "keypad_lock",
            1 => "keypad_unlock",
            // Manual says 0x0001 but the lock sends 0x0002 when you unlock it using the keypad
            2 => "keypad_unlock",
            512 => "manual_lock",
            513 => "manual_unlock",
            520 => "key_lock",
            521 => "key_unlock",
            528 => "fingerprint_lock",
            529 => "fingerprint_unlock",
            768 => "rfid_lock",
            769 => "rfid_unlock",
            65293 => "lock",
            65294 => "zigbee_unlock",
        };
        if value != () {
            return #{ action: value };
        }
        log_warning(`Unknown lock status with source ${js_string(raw.get(3))} and event code ${js_string(raw.get(4))}`);
    } }
}

// tzLocal.easycode_auto_relock
fn tz_auto_relock() {
    #{ key: ["auto_relock"], convert_set: |key, value, meta| #{
        actions: [zcl::write("closuresDoorLock", "autoRelockTime", "uint32", if js_truthy(value) { 1 } else { 0 })],
        state: #{ auto_relock: value },
    } }
}
