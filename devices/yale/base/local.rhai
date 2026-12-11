// Extends local to herdsman's src/devices/yale.ts that several definitions share. Scripts use
// them with `import "local";` as `local::lock_extend()`.

// lockExtend(meta = {}, lockStateOptions = null, binds = ["closuresDoorLock", "genPowerCfg"]):
// the lock converters with fz.battery (`meta.battery`), pinCodeCount 250 unless `meta` sets it;
// configure binds `binds` on endpoint 1, reports lockState (unless `lockStateOptions` is false;
// its `max` replaces the hour), the battery percentage and, where the lock accepts it, the
// battery alarm state.
fn lock_extend() {
    lock_extend(#{}, (), ["closuresDoorLock", "genPowerCfg"])
}

fn lock_extend(meta) {
    lock_extend(meta, (), ["closuresDoorLock", "genPowerCfg"])
}

fn lock_extend(meta, lock_state_options) {
    lock_extend(meta, lock_state_options, ["closuresDoorLock", "genPowerCfg"])
}

fn lock_extend(meta, lock_state_options, binds) {
    let battery = if "battery" in meta { meta.battery } else { #{} };
    let ep1 = #{ endpoint: 1 };
    let configure = [];
    for cluster in binds {
        configure.push(zcl::bind(cluster, ep1));
    }
    if type_of(lock_state_options) != "bool" || lock_state_options {
        let max = 3600;
        if type_of(lock_state_options) == "map" && "max" in lock_state_options {
            max = lock_state_options.max;
        }
        configure.push(zcl::report("closuresDoorLock", "lockState", 0, max, 0, ep1));
    }
    configure.push(zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, ep1));
    configure.push(zcl::read("genPowerCfg", ["batteryPercentageRemaining"], ep1));
    // fails for some (herdsman-converters pull 5414)
    configure.push(zcl::attempt([
        zcl::report("genPowerCfg", "batteryAlarmState", 3600, 65000, 0, ep1),
        zcl::read("genPowerCfg", ["batteryAlarmState"], ep1),
    ]));
    extend(#{
        from_zigbee: [
            fz::lock(),
            fz::battery(battery),
            fz::lock_operation_event(),
            fz::lock_programming_event(),
            fz::lock_pin_code_response(),
            fz::lock_user_status_response(),
        ],
        to_zigbee: [
            tz::lock(),
            tz::pincode_lock(),
            tz::lock_userstatus(),
            tz::lock_auto_relock_time(),
            tz::lock_sound_volume(),
        ],
        exposes: [
            e::lock(),
            e::battery(),
            e::pincode(),
            e::lock_action(),
            e::lock_action_source_name(),
            e::lock_action_user(),
            e::auto_relock_time().with_value_min(0).with_value_max(3600),
            e::sound_volume(),
            e::battery_low(),
        ],
        configure: configure,
        pin_code_count: if "pin_code_count" in meta { meta.pin_code_count } else { 250 },
    })
}

// herdsman's operation event names (fz.lock_operation_event)
const OPERATION_EVENTS = ["unknown", "lock", "unlock", "lock_failure_invalid_pin_or_id",
    "lock_failure_invalid_schedule", "unlock_failure_invalid_pin_or_id",
    "unlock_failure_invalid_schedule", "one_touch_lock", "key_lock", "key_unlock", "auto_lock",
    "schedule_lock", "schedule_unlock", "manual_lock", "manual_unlock",
    "non_access_user_operational_event"];

// `frame[i]` of a raw frame, `()` past its end (JavaScript's undefined)
fn byte_at(frame, i) {
    if i < frame.len() { frame[i] } else { () }
}

// `lookup[key] ?? fallback`
fn name_of(lookup, key, fallback) {
    if type_of(key) == "i64" && key >= 0 && key < lookup.len() { lookup[key] } else { fallback }
}

// `a | (b << 8)` of two bytes that may be undefined (0 in a bitwise operation)
fn uint16_le(a, b) {
    let a = if a == () { 0 } else { a };
    let b = if b == () { 0 } else { b };
    a | (b << 8)
}

// fzLocal.ymc_action (YMC420-W, YDM60): the operation event of a raw closuresDoorLock frame,
// its action from byte 3 and the user from byte 5 (no state: lockState reports it)
fn fz_ymc_action() {
    #{ cluster: "closuresDoorLock", types: ["raw"], convert: |msg, meta| {
        let frame = msg.data.raw;
        let actions = ["password_unlock", "unlock", "auto_lock", "rfid_unlock", "fingerprint_unlock",
            "unlock_failure_invalid_pin_or_id", "unlock_failure_invalid_schedule", "one_touch_lock",
            "key_lock", "key_unlock", "auto_lock", "schedule_lock", "schedule_unlock", "manual_lock",
            "manual_unlock", "non_access_user_operational_event"];
        let result = #{ action: name_of(actions, byte_at(frame, 3), "unknown") };
        let user = byte_at(frame, 5);
        if user != () { result.action_source_user = user; }
        result
    } }
}

// fzLocal.solis_action (SOLIS01): the operation event notification in a frame herdsman can't
// parse: source in byte 3, event code in byte 4, user in bytes 5..6
fn fz_solis_action() {
    #{ cluster: "closuresDoorLock", types: ["raw"], convert: |msg, meta| {
        let frame = msg.data.raw;
        let source = byte_at(frame, 3);
        let code = byte_at(frame, 4);
        let sources = ["keypad", "rf", "manual", "rfid", "indeterminate"];
        #{
            action: name_of(global::OPERATION_EVENTS, code, `unknown_${if code == () { "undefined" } else { code }}`),
            action_source_name: name_of(sources, source, `unknown_${if source == () { "undefined" } else { source }}`),
            action_user: uint16_le(byte_at(frame, 5), byte_at(frame, 6)),
        }
    } }
}

// fzLocal.lia_action (LIA): as solis_action, with action_source, and source 4 the fingerprint
fn fz_lia_action() {
    #{ cluster: "closuresDoorLock", types: ["raw"], convert: |msg, meta| {
        let frame = msg.data.raw;
        let source = byte_at(frame, 3);
        let code = byte_at(frame, 4);
        let sources = ["keypad", "rf", "manual", "rfid", "fingerprint"];
        let result = #{
            action: name_of(global::OPERATION_EVENTS, code, `unknown_${if code == () { "undefined" } else { code }}`),
            action_source_name: name_of(sources, source, `unknown_${if source == () { "undefined" } else { source }}`),
            action_user: uint16_le(byte_at(frame, 5), byte_at(frame, 6)),
        };
        if source != () { result.action_source = source; }
        result
    } }
}

// YAYRD256HA2619's genAlarms converter: lock events from the alarm codes of cluster 0xFC00; an
// unknown code is the action "unknown", and the lock state is read instead
fn fz_yayrd256_alarm() {
    extend(#{
        from_zigbee: [#{ cluster: "genAlarms", types: ["commandAlarm"], convert: |msg, meta| {
            if msg.data.clusterid != 64512 { return #{}; }
            switch msg.data.alarmcode {
                9 => #{ action: "error_jammed", state: "UNLOCK", lock_state: "not_fully_locked" },
                21 => #{ action: "manual_lock", state: "LOCK", lock_state: "locked" },
                22 => #{ action: "manual_unlock", state: "UNLOCK", lock_state: "unlocked" },
                24 => #{ action: "lock", state: "LOCK", lock_state: "locked" },
                25 => #{ action: "unlock", state: "UNLOCK", lock_state: "unlocked" },
                27 => #{ action: "auto_lock", state: "LOCK", lock_state: "locked" },
                _ => #{ action: "unknown" },
            }
        } }],
        responders: [#{ cluster: "genAlarms", types: ["commandAlarm"], respond: |msg, meta| {
            let code = msg.data.alarmcode;
            if msg.data.clusterid != 64512 || [9, 21, 22, 24, 25, 27].contains(code) { return []; }
            log_warning(`Unrecognized Operation Event (${code})`);
            [zcl::optional(zcl::read("closuresDoorLock", ["lockState"], #{ endpoint: msg.endpoint }))]
        } }],
    })
}

// fzLocal.c4_alarm (ZYA-C4-MOD-S): lock alarms of the ASSA cluster (64512); tamper and battery_low
// don't clear by themselves, so an alarm without them resets them. The battery level is read after
// each alarm (c4_alarm_read).
fn fz_c4_alarm() {
    #{ cluster: "genAlarms", types: ["commandAlarm"],
       convert: |msg, meta| {
           if msg.data.clusterid != 64512 { return #{}; }
           let result = switch msg.data.alarmcode {
               9 => #{ state: "UNLOCKED", lock_state: "not_fully_locked", alarm: "deadbolt_jammed" },
               18 => #{ action: "keypad_lock", state: "LOCKED", lock_state: "locked" },
               19 => #{ action: "keypad_unlock", state: "UNLOCKED", lock_state: "unlocked" },
               21 => #{ action: "manual_lock_key_or_thumbturn", state: "LOCKED", lock_state: "locked" },
               22 => #{ action: "manual_unlock_key_or_thumbturn", state: "UNLOCKED", lock_state: "unlocked" },
               24 => #{ action: "lock_module", state: "LOCKED", lock_state: "locked" },
               25 => #{ action: "unlock_module", state: "UNLOCKED", lock_state: "unlocked" },
               27 => #{ action: "auto_lock", state: "LOCKED", lock_state: "locked" },
               32 => #{ action: "manual_lock_touch", state: "LOCKED", lock_state: "locked" },
               48 => #{ alarm: "lock_reset_to_factory_defaults" },
               112 => #{ alarm: "master_code_changed" },
               113 => #{ alarm: "duplicate_pin_code_error" },
               128 => #{ alarm: "battery_replaced", battery_low: false },
               129 => #{ alarm: "handing_cycle_completed_right" },
               130 => #{ alarm: "rf_module_power_cycled" },
               131 => #{ alarm: "handing_cycle_completed_left" },
               161 => #{ alarm: "tamper_alarm_keypad_attempts", tamper: true },
               162 => #{ alarm: "tamper_alarm_front_escutcheon", tamper: true },
               167 => #{ alarm: "tamper_alarm_low_battery", tamper: true, battery_low: true },
               168 => #{ alarm: "tamper_alarm_critical_battery", tamper: true, battery_low: true },
               169 => #{ alarm: "low_battery", battery_low: true },
           };
           if result == () {
               throw `Key '${js_string(msg.data.alarmcode)}' not found in: [9, 18, 19, 21, 22, 24, 25, 27, 32, 48, 112, 113, 128, 129, 130, 131, 161, 162, 167, 168, 169]`;
           }
           if !("tamper" in result) { result.tamper = false; }
           if !("battery_low" in result) { result.battery_low = false; }
           result
       } }
}

fn c4_alarm() {
    extend(#{
        from_zigbee: [fz_c4_alarm()],
        // the lock's attributes aren't reported: read the battery level (a failure is only logged)
        responders: [#{ cluster: "genAlarms", types: ["commandAlarm"],
            respond: |msg, meta| [zcl::optional(zcl::read("manuSpecificAssaDoorLock", ["batteryLevel"], #{ endpoint: msg.endpoint }))] }],
    })
}

// fzLocal.c4_assa_lock_attribute: the lock's settings (a value 0 / false is skipped, as herdsman's
// truthiness checks do; `language` lands in lock_mode as in herdsman)
fn fz_c4_assa_lock_attribute() {
    #{ cluster: "manuSpecificAssaDoorLock", types: ["readResponse"],
       convert: |msg, meta| {
           let data = msg.data;
           let result = #{};
           if js_truthy(data.autoLockTime) {
               result.auto_lock_time = get_from_lookup(data.autoLockTime, [["0", "off"], ["30", "30seconds"], ["60", "60seconds"], ["120", "2minutes"], ["180", "3minutes"]]);
           }
           if js_truthy(data.wrongCodeAttempts) { result.wrong_code_attempts = data.wrongCodeAttempts; }
           if js_truthy(data.shutdownTime) { result.shutdown_time = data.shutdownTime; }
           if js_truthy(data.batteryLevel) { result.battery = data.batteryLevel; result.battery_low = data.batteryLevel <= 15; }
           if js_truthy(data.insideEscutcheonLED) { result.inside_escutcheon_led = data.insideEscutcheonLED == 1; }
           if js_truthy(data.volume) { result.volume = get_from_lookup(data.volume, [["1", "silent"], ["2", "low"], ["3", "high"]]); }
           if js_truthy(data.lockMode) { result.lock_mode = get_from_lookup(data.lockMode, [["0", "normal"], ["1", "vacation"], ["2", "privacy"]]); }
           if js_truthy(data.language) { result.lock_mode = get_from_lookup(data.language, [["1", "english"], ["2", "spanish"], ["3", "french"]]); }
           if js_truthy(data.allCodesLockout) { result.all_codes_lockout = data.allCodesLockout; }
           if js_truthy(data.oneTouchLocking) { result.one_touch_locking = data.oneTouchLocking; }
           if js_truthy(data.privacyButtonSetting) { result.privacy_button = data.privacyButtonSetting; }
           if js_truthy(data.numberLogRecordsSupported) { result.number_log_records_supported = data.numberLogRecordsSupported; }
           if js_truthy(data.numberPinsSupported) { result.number_pins_supported = data.numberPinsSupported; }
           if js_truthy(data.numberScheduleSlotsPerUser) { result.number_schedule_slots_per_user = data.numberScheduleSlotsPerUser; }
           if js_truthy(data.alarmMask) { result.alarm_mask = data.alarmMask; }
           result
       } }
}

fn tz_c4_setting(key, attribute, lookup) {
    #{ key: [key],
       convert_set: |key, value, meta| {
           let state = #{};
           state[key] = value;
           #{ actions: [zcl::write("manuSpecificAssaDoorLock", attribute, "uint8", get_from_lookup(value, lookup), #{ disable_default_response: true })],
              state: state }
       },
       convert_get: |key, meta| [zcl::read("manuSpecificAssaDoorLock", [attribute])] }
}
