// Intelbras IFR 7001 — Smart mortise door lock
// Port of the zigbee-herdsman-converters definition (src/devices/intelbras.ts).
// Tuya's encrypted lock protocol on cluster 0xef00: configure exchanges a base key and a session
// key (AES-128-ECB), then the lock's datapoints come encrypted. The session and its counters are
// `device.meta.intelbrasLock`; the store holds the working copy, so that a frame's converter, its
// responder (which sends what the converter queued) and the next frame see the same counters.
// A PIN or fingerprint enrollment / deletion in progress is in the store too; its timeout is a
// timer publishing `timeout` and a stored deadline after which it counts as over.

const SESSION = "intelbras_session";
const QUEUE = "intelbras_queue";
const OPERATION = "intelbras_credential";
const SEQUENCES = "intelbras_sequences";
const COMMANDS = [["dataRequest", 0x00], ["dataResponse", 0x01], ["report", 0x02], ["baseKey", 0x21], ["sessionKey", 0x22],
    ["logReport", 0x23], ["syncTime", 0x24], ["gatewayStatus", 0x25]];
const CREDENTIAL_KINDS = #{ pin: 1, fingerprint: 3 };
const NO_SESSION = "No encrypted session, wake up the lock and reconfigure";

fn commands() {
    let c = #{};
    for x in global::COMMANDS { c[x[0]] = #{ id: x[1], parameters: [#{ name: "payload", type: "buffer" }] }; }
    c
}

fn be16(v) { [(v >> 8) & 0xff, v & 0xff] }
fn be32(v) { [(v >> 24) & 0xff, (v >> 16) & 0xff, (v >> 8) & 0xff, v & 0xff] }
fn point(dp, kind, value) { [dp, kind] + be16(value.len()) + value }
fn uuid_key(meta) { buffer::from_latin1(meta.device.ieee_address.sub_string(2)) }

fn session(meta) { store_get(meta, global::SESSION) ?? meta.device.meta.intelbrasLock }
fn save(meta, s) { store_put(meta, global::SESSION, s); }

// What to send once the converter (or `/set`, configure) returns
fn queue(meta, actions) { let q = store_get(meta, global::QUEUE) ?? []; q += actions; store_put(meta, global::QUEUE, q); }
fn take(meta) { let q = store_get(meta, global::QUEUE) ?? []; store_clear(meta, global::QUEUE); q }

fn next_sequence(meta) {
    let s = session(meta);
    s.sequence = if s.sequence >= 65000 { 1 } else { s.sequence + 1 };
    save(meta, s);
    s.sequence
}

// herdsman's `send`: the counters saved, then the encrypted frame (`key`: the session's
// without one); the save and the command
fn send_actions(meta, command, plain, key) {
    let s = session(meta);
    s.replay = if s.replay >= 65000 { 1 } else { s.replay + 1 };
    save(meta, s);
    let tail = be32(date_now() / 1000) + be16(s.replay);
    let payload = crypto::aes_128_ecb_encrypt(key ?? buffer::from_hex(s.key), plain + tail);
    [zcl::set_device_meta("intelbrasLock", s),
     zcl::command("intelbrasLock", command, #{ payload: payload },
         #{ endpoint: 1, disable_default_response: true, disable_response: true, send_policy: "immediate" })]
}

fn send(meta, command, plain, key) { queue(meta, send_actions(meta, command, plain, key)); }
fn send(meta, command, plain) { send(meta, command, plain, ()); }

// The credential operation in progress, `()` when none or when its time is over
fn operation(meta) {
    let op = store_get(meta, global::OPERATION);
    if op != () && date_now() >= op.expires { store_clear(meta, global::OPERATION); return (); }
    op
}

fn clear_credential(meta) {
    let op = operation(meta);
    store_clear(meta, global::OPERATION);
    if op != () { queue(meta, [zcl::cancel_timers(global::OPERATION)]); }
    op
}

fn interrupt_credential(meta) {
    if clear_credential(meta) != () {
        queue(meta, [zcl::publish_state(#{ credential_status: "interrupted", credential_error: "interrupted" })]);
    }
}

fn start_session(meta) {
    interrupt_credential(meta);
    let previous = session(meta);
    let s = #{ phase: "base", baseKey: crypto::random_bytes(16).to_hex(), nonce: crypto::random_bytes(4).to_hex(),
        sequence: previous?.sequence ?? 1, replay: previous?.replay ?? 1 };
    s.authKey = previous?.authKey ?? {
        let text = js_string(crypto::random_int(100000000));
        while text.len() < 8 { text = "0" + text; }
        text
    };
    save(meta, s);
    send(meta, "baseKey", be16(next_sequence(meta)) + point(86, 0, buffer::from_hex(s.baseKey)), uuid_key(meta));
}

fn credential_request(action, value) {
    let allowed = ["type", "member_id", "administrator"] + if action == "delete" { ["credential_id"] } else { [] };
    let invalid = type_of(value) != "map" || value.keys().some(|k| !(k in allowed)) || !(value.type in ["pin", "fingerprint"])
        || !is_integer(value.member_id) || value.member_id < 1 || value.member_id > 999
        || ("administrator" in value && type_of(value.administrator) != "bool")
        || (action == "delete" && (!is_integer(value.credential_id) || value.credential_id < 1 || value.credential_id > 998));
    if invalid { throw "Invalid credential request; deletion requires exactly one credential ID (1-998)"; }
    value + #{ administrator: value.administrator ?? false }
}

// herdsman's `credentialReply`: the lock's answer to an enrollment (DP 54) or a deletion (DP 55)
fn credential_reply(meta, dp, sequence, value) {
    if value.len() != 9 || !(value[0] in [1, 3]) || value[2] > 1 { return #{}; }
    let kind = if value[0] == 1 { "pin" } else { "fingerprint" };
    let stage = value[1];
    let member = value.read_uint16_be(3);
    let id = value.read_uint16_be(5);
    if member < 1 || member > 999 || id < 1 || id > 999 || (dp == 54 && !(stage in [0, 0xfc, 0xfd, 0xfe, 0xff]))
        || (dp == 55 && (stage != 0 || value[7] != 1)) {
        return #{};
    }
    let seen = store_get(meta, global::SEQUENCES) ?? [];
    if dp == 54 && !(sequence in seen) { seen.push(sequence); }
    while seen.len() > 64 { seen.remove(0); }
    store_put(meta, global::SEQUENCES, seen);
    let op = operation(meta);
    if op != () {
        let r = op.request;
        if (if op.action == "enroll" { 54 } else { 55 }) != dp || r.type != kind || r.member_id != member || r.administrator != (value[2] != 0) {
            return #{};
        }
        if dp == 55 {
            if sequence != op.sequence || id != r.credential_id { return #{}; }
        } else {
            // Enrollment uses a lock-assigned sequence, not the request sequence. Bind it on the initial reply.
            if sequence in op.previousSequences { return #{}; }
            if stage == 0 && op.responseSequence == () && id != 999 {
                op.responseSequence = sequence;
                op.assignedId = id;
                store_put(meta, global::OPERATION, op);
            }
            // Cancellation may use a fresh lock-assigned sequence with the allocation sentinel.
            let cancelled = stage == 0xfe && op.cancelSequence != ()
                && (sequence == op.responseSequence || sequence == op.cancelSequence || id == 999) && (id == 999 || id == op.assignedId);
            let rejected = stage == 0xfd && op.responseSequence == ();
            if !cancelled && !rejected && (sequence != op.responseSequence || id != op.assignedId) { return #{}; }
        }
    }
    let status = if dp == 55 { if value[8] == 0xff { "success" } else { "failed" } }
        else { switch stage { 0 => "enrolling", 252 => "enrolling", 253 => "failed", 254 => "cancelled", 255 => "success" } };
    let error = if status != "failed" { "none" }
        else if dp == 54 {
            switch value[8] { 0 => "timeout", 1 => "rejected", 2 => "duplicate", 3 => "capacity", 4 => "invalid_pin", 5 => "pin_length",
                6 => "invalid_type", 7 => "busy", 8 => "busy", 254 => "not_found", _ => "rejected" }
        } else { switch value[8] { 1 => "not_found", 2 => "protected", _ => "rejected" } };
    let result = #{
        credential_operation: if dp == 54 { "enroll" } else { "delete" },
        credential_status: status,
        credential_type: kind,
        credential_member: member,
        credential_administrator: value[2] != 0,
        credential_id: if id == 999 { () } else { id },
        credential_code: value[8],
        credential_error: error,
    };
    if dp == 54 {
        if stage == 0 { result.credential_total = value[7]; result.credential_progress = 0; }
        else if stage == 0xfc || stage == 0xff { result.credential_progress = value[7]; }
    }
    if op != () && status in ["success", "failed", "cancelled"] { clear_credential(meta); }
    result
}

// The base and session key answers of the session's set-up
fn negotiate(msg, meta, s) {
    let payload = msg.data.payload;
    if msg.type == "commandBaseKey" && s.phase == "base" {
        if crypto::aes_128_ecb_decrypt(uuid_key(meta), payload).get(2) != 86 { return; }
        s.phase = "session";
        save(meta, s);
        send(meta, "sessionKey", be16(next_sequence(meta)) + point(85, 0, buffer::from_hex(s.nonce)), buffer::from_hex(s.baseKey));
    } else if msg.type == "commandSessionKey" && s.phase == "session" {
        let plain = crypto::aes_128_ecb_decrypt(buffer::from_hex(s.baseKey), payload);
        if plain.len() != 10 || plain[2] != 85 { return; }
        s.key = s.nonce + plain.extract(6, 4).to_hex() + buffer::from_utf8("tuya22ff").to_hex();
        s.phase = "ready";
        save(meta, s);
        let utc = date_now() / 1000;
        send(meta, "syncTime", be16(next_sequence(meta)) + be32(utc) + be32(utc - timezone_offset() * 60));
        send(meta, "gatewayStatus", be16(next_sequence(meta)) + [1]);
        // Register remote authorization (DP48): flag, key ID 1, validity window, max uses, 8 digit key.
        let valid_to = utc + 4 * 365 * 86400;
        let auth = [1] + be16(1) + be32(utc - 300) + be32(if valid_to < 0x7fffffff { valid_to } else { 0x7fffffff }) + be16(0xffff)
            + buffer::from_latin1(s.authKey);
        send(meta, "dataRequest", be16(next_sequence(meta)) + point(48, 0, auth));
        log_info("Encrypted session established");
    }
}

fn fz_lock() {
    let types = ["commandDataResponse", "commandReport", "commandBaseKey", "commandSessionKey", "commandLogReport"];
    extend(#{
        from_zigbee: [#{ cluster: "intelbrasLock", types: types, convert: |msg, meta| {
            let s = session(meta);
            if s == () { return (); }
            if msg.type == "commandBaseKey" || msg.type == "commandSessionKey" { negotiate(msg, meta, s); return (); }
            if s.phase != "ready" { return (); }
            let plain = ();
            try {
                plain = crypto::aes_128_ecb_decrypt(buffer::from_hex(s.key), msg.data.payload);
            } catch {
                log_warning("Failed to decrypt frame, renegotiating session");
                start_session(meta);
                return ();
            }
            let log = msg.type == "commandLogReport";
            if log { send(meta, "logReport", plain.extract(0, 7)); }
            let result = #{};
            let offset = if log { 7 } else { 2 };
            while offset + 4 <= plain.len() {
                let dp = plain[offset];
                let kind = plain[offset + 1];
                let length = plain.read_uint16_be(offset + 2);
                if offset + 4 + length > plain.len() { break; }
                let value = plain.extract(offset + 4, length);
                offset += 4 + value.len();
                if log && kind == 2 && dp in [1, 2, 41] {
                    result.action = switch dp { 1 => "access_fingerprint", 2 => "access_pin", _ => "access_remote" };
                } else if !log && dp == 57 {
                    result.state = if js_truthy(value.get(0)) { "UNLOCK" } else { "LOCK" };
                } else if !log && dp == 10 {
                    result.battery = value.read_uint32_be(0);
                } else if !log && dp == 19 {
                    result.sound_volume = js_text(value.get(0));
                } else if !log && kind == 0 && (dp == 54 || dp == 55) {
                    result += credential_reply(meta, dp, plain.read_uint16_be(0), value);
                } else if !log && (dp == 48 || dp == 49) && value.get(0) != 0 {
                    log_warning(`DP${dp} rejected by lock (status ${js_text(value.get(0))})`);
                }
            }
            result
        } }],
        // what the converter queued
        responders: [#{ cluster: "intelbrasLock", types: types, respond: |msg, meta| take(meta) }],
    })
}

fn tz_credentials() {
    #{ key: ["credential_enroll", "credential_delete", "credential_cancel"],
       convert_set: |key, value, meta| {
           if session(meta)?.phase != "ready" { throw global::NO_SESSION; }
           let op = operation(meta);
           let cancel = key == "credential_cancel";
           if cancel {
               if value != "CANCEL" || op?.action != "enroll" || op.cancelSequence != () { throw "No cancellable enrollment"; }
               op.cancelSequence = next_sequence(meta);
               store_put(meta, global::OPERATION, op);
           } else {
               if op != () { throw "A credential operation is already active"; }
               let action = if key == "credential_enroll" { "enroll" } else { "delete" };
               let request = credential_request(action, value);
               let ms = if action == "enroll" { 90000 } else { 15000 };
               op = #{ action: action, request: request, sequence: next_sequence(meta),
                   previousSequences: store_get(meta, global::SEQUENCES) ?? [], expires: date_now() + ms };
               store_put(meta, global::OPERATION, op);
               queue(meta, [
                   zcl::timer(global::OPERATION, ms, zcl::publish_state(#{ credential_status: "timeout", credential_error: "timeout" })),
                   zcl::publish_state(#{ credential_operation: action, credential_status: "starting", credential_error: "none",
                       credential_code: (), credential_type: request.type, credential_member: request.member_id,
                       credential_administrator: request.administrator, credential_id: request.credential_id,
                       credential_progress: 0, credential_total: 0 }),
               ]);
           }
           let r = op.request;
           let payload = [global::CREDENTIAL_KINDS[r.type], if cancel { 0xfe } else { 0 }, if r.administrator { 1 } else { 0 }]
               + be16(js_int(r.member_id)) + be16(if op.action == "enroll" { 999 } else { js_int(r.credential_id) })
               + if op.action == "delete" { [1] } else { [] };
           let sent = send_actions(meta, "dataRequest",
               be16(if cancel { op.cancelSequence } else { op.sequence }) + point(if op.action == "enroll" { 54 } else { 55 }, 0, payload), ());
           // Delivery can be uncertain: keep tracking replies until timeout, never resend automatically.
           queue(meta, [sent[0], zcl::attempt([sent[1]], [
               zcl::publish_state(#{ credential_status: "unknown", credential_error: "delivery" }),
               zcl::fail("Credential delivery uncertain; wait for a reply or timeout before retrying"),
           ])]);
           take(meta)
       } }
}

fn tz_lock() {
    #{ key: ["state", "sound_volume"],
       convert_set: |key, value, meta| {
           if operation(meta) != () { throw "A credential operation is active; wait for its result or cancel enrollment"; }
           let s = session(meta);
           if s?.phase != "ready" { throw global::NO_SESSION; }
           if key == "state" {
               let control = [if js_string(value).to_upper() == "UNLOCK" { 1 } else { 0 }] + be16(1) + buffer::from_latin1(s.authKey) + be16(1);
               send(meta, "dataRequest", be16(next_sequence(meta)) + point(49, 0, control));
           } else {
               send(meta, "dataRequest", be16(next_sequence(meta)) + point(19, 4, buffer::from([js_number(value)])));
           }
           take(meta)
       } }
}

fn credential_form(action) {
    let form = e::composite(`credential_${action}`, `credential_${action}`, access::SET)
        .with_description(if action == "enroll" {
            "Start enrollment, then enter PIN or present finger on the lock. No PIN is sent via MQTT."
        } else {
            "Delete one credential using the member, role and ID reported by the lock."
        })
        .with_feature(e::enum_("type", access::SET, ["pin", "fingerprint"]))
        .with_feature(e::numeric("member_id", access::SET).with_value_min(1).with_value_max(999))
        .with_feature(e::binary("administrator", access::SET, true, false));
    if action == "delete" { form = form.with_feature(e::numeric("credential_id", access::SET).with_value_min(1).with_value_max(998)); }
    form
}

device(#{
    fingerprint: [
        #{ model_id: "TY0A01", manufacturer_name: "_TYST12_snr3p274" },
    ],
    model: "IFR 7001",
    vendor: "Intelbras",
    description: "Smart mortise door lock",

    extend: [
        custom_cluster("intelbrasLock", 0xef00, #{}, #{ commands: commands(), commands_response: commands() }),
    ],

    from_zigbee: [fz_lock()],
    to_zigbee: [tz_lock(), tz_credentials()],

    exposes: [
        e::lock().remove_feature("lock_state").set_access("state", access::STATE_SET),
        e::battery(),
        e::enum_("sound_volume", access::STATE_SET, ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"]).with_description("Volume level (0 = mute)"),
        e::action(["access_fingerprint", "access_pin", "access_remote"]),
        credential_form("enroll"),
        credential_form("delete"),
        e::enum_("credential_cancel", access::SET, ["CANCEL"]).with_description("Cancel active enrollment; wait for the lock to confirm."),
        e::enum_("credential_operation", access::STATE, ["enroll", "delete"]),
        e::enum_("credential_status", access::STATE, ["starting", "enrolling", "success", "failed", "cancelled", "timeout", "interrupted", "unknown"]),
        e::enum_("credential_error", access::STATE, ["none", "timeout", "rejected", "not_found", "protected", "duplicate", "capacity",
            "invalid_pin", "pin_length", "invalid_type", "busy", "interrupted", "delivery"]),
        e::enum_("credential_type", access::STATE, ["pin", "fingerprint"]),
        e::numeric("credential_member", access::STATE).with_value_min(1).with_value_max(999),
        e::numeric("credential_id", access::STATE).with_value_min(1).with_value_max(998).with_description("ID reported by the lock; no local user database."),
        e::binary("credential_administrator", access::STATE, true, false),
        e::numeric("credential_progress", access::STATE).with_value_min(0).with_value_max(255),
        e::numeric("credential_total", access::STATE).with_value_min(0).with_value_max(255),
        e::numeric("credential_code", access::STATE).with_value_min(0).with_value_max(255).with_description("Last result code reported by the lock."),
    ],

    // Reconfiguring must not discard a working session; decryption failures still renegotiate.
    configure: [zcl::computed(|meta| {
        let s = session(meta);
        if s?.phase == "ready" && regex_test(`^[0-9a-f]{32}$`, s.key ?? "", "i") { return []; }
        start_session(meta);
        take(meta)
    })],
});
