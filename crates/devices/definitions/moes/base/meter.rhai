// Moes energy meters (ZM6LT1, ZM7LT3): the moesMeter* helpers of src/devices/moes.ts.
//
// The meters send long datapoint reports in segments over the Zosung IR transmit cluster
// (moesMeterSegments): a start command announces the length, the coordinator asks for 0x38 byte
// fragments, and the reassembled payload is a list of packed Tuya datapoints, decoded with the
// definition's datapoint table. The transfers in progress are kept in the store (herdsman keeps
// them in a module Map) and dropped after 60 s; the converters leave the commands to send in the
// store, and the responder sends them.

const THRESHOLDS = [
    ["over_current_threshold", 1, 1, 63],
    ["over_voltage_threshold", 3, 230, 300],
    ["under_voltage_threshold", 4, 90, 190],
];
const CHUNK_LENGTH = 0x38;
const MAX_LENGTH = 4096;
const TRANSFERS = "moes_meter_transfers";

// moesMeterBytes: a raw datapoint is a byte array already
fn bytes_of(value) {
    switch type_of(value) {
        "array" => value,
        "string" => buffer::from_base64(value),
        _ => [],
    }
}

// moesThreePhaseData: DP 6 / 7 / 8 of a phase
fn three_phase_data(value, index) {
    let bytes = bytes_of(value);
    if bytes.len() != 18 || bytes[0] != 0x02 || bytes[1] != 0x0f { return #{}; }
    let flags = bytes[17];
    let sign = |bit| if (flags & bit) != 0 { -1 } else { 1 };
    let result = #{};
    result[`voltage_l${index}`] = bytes.read_uint16_be(2) / 10.0;
    result[`current_l${index}`] = (sign.call(0x01) * bytes.read_uint_be(4, 3)) / 1000.0;
    result[`power_l${index}`] = sign.call(0x02) * bytes.read_uint_be(7, 3);
    result[`power_reactive_l${index}`] = sign.call(0x04) * bytes.read_uint_be(10, 3);
    result[`power_apparent_l${index}`] = bytes.read_uint_be(13, 3);
    result[`power_factor_l${index}`] = bytes[16] / 100.0;
    result
}

// moesMeterAlarmStatus: DP 10
fn alarm_status(value) {
    let number = js_number(value);
    if !is_integer(number) || number < 0 { return js_string(value); }
    let bits = number.to_int() & 0xffffffff;
    if bits == 0 { return "normal"; }
    let alarms = [];
    if (bits & 0x01) != 0 { alarms.push("over_current_alarm"); }
    if (bits & 0x04) != 0 { alarms.push("over_voltage_alarm"); }
    if (bits & 0x08) != 0 { alarms.push("under_voltage_alarm"); }
    let unknown = bits & (0xffffffff ^ 0x0d);
    if unknown != 0 { alarms.push(`unknown_fault_bits_0x${unknown.to_hex()}`); }
    alarms.reduce(|s, a, i| if i == 0 { a } else { s + ", " + a }, "")
}

// moesMeterAlarmSettings: DP 17, 4 byte records [id, _, value (2 bytes)]
fn alarm_settings(value, names) {
    let bytes = bytes_of(value);
    let raw = bytes.to_hex();
    raw.make_upper();
    let result = #{ alarm_settings_raw: raw };
    if bytes.is_empty() || bytes.len() % 4 != 0 { return result; }
    let offset = 0;
    while offset < bytes.len() {
        for name in names {
            for spec in global::THRESHOLDS {
                if spec[0] == name && spec[1] == bytes[offset] { result[name] = bytes.read_uint16_be(offset + 2); }
            }
        }
        offset += 4;
    }
    result
}

fn alarm_settings(value) {
    alarm_settings(value, global::THRESHOLDS.map(|spec| spec[0]))
}

// moesMeterEncodeThreshold: the DP 17 records last reported with one threshold changed
fn encode_threshold(value, meta, name, min, max) {
    let spec = global::THRESHOLDS.filter(|s| s[0] == name);
    if spec.is_empty() { throw `Unknown alarm threshold: ${name}`; }
    if min == () { min = spec[0][2]; max = spec[0][3]; }
    let threshold = js_number(value);
    if !is_integer(threshold) || threshold < min || threshold > max {
        throw `${name} must be an integer between ${min} and ${max}`;
    }
    let raw = meta.state.alarm_settings_raw;
    if type_of(raw) != "string" || !regex_test("^(?:[a-fA-F0-9]{8})+$", raw) { throw "Wait for a valid DP17 report before changing alarm thresholds"; }
    let bytes = buffer::from_hex(raw);
    let count = 0;
    let offset = 0;
    while offset < bytes.len() {
        if bytes[offset] == spec[0][1] {
            bytes.write_uint16_be(threshold.to_int(), offset + 2);
            count += 1;
        }
        offset += 4;
    }
    if count != 1 { throw `Expected exactly one DP17 record for ${name}`; }
    bytes
}

// moesMeterThresholdEntry
fn threshold_entry(name) {
    [17, name, #{ to: |value, meta| encode_threshold(value, meta, name, (), ()) }, #{ optimistic: false }]
}

// moesMeterThreePhaseExposes
fn three_phase_exposes(index) {
    [
        e::numeric(`voltage_l${index}`, access::STATE).with_unit("V").with_description(`Phase L${index} voltage`),
        e::numeric(`current_l${index}`, access::STATE).with_unit("A").with_description(`Phase L${index} current`),
        e::numeric(`power_l${index}`, access::STATE).with_unit("W").with_description(`Phase L${index} active power`),
        e::numeric(`power_reactive_l${index}`, access::STATE).with_unit("var").with_description(`Phase L${index} reactive power`),
        e::numeric(`power_apparent_l${index}`, access::STATE).with_unit("VA").with_description(`Phase L${index} apparent power`),
        e::numeric(`power_factor_l${index}`, access::STATE).with_description(`Phase L${index} power factor (0 to 1)`),
    ]
}

// moesMeterButton
fn button(name, description) {
    e::enum_(name, access::SET, ["press"]).with_description(description).with_category("config")
}

// moesMeterPress
fn press(value, name) {
    if value != "press" { throw `${name} expects 'press'`; }
}

// moesMeterDecodePackedDps: [seq (2 bytes)] then [dp, type, length (2 bytes), data]..
fn decode_packed_dps(payload) {
    if payload.len() < 2 { throw "Segmented payload too short"; }
    let datapoints = [];
    let offset = 2;
    while offset < payload.len() {
        if offset + 4 > payload.len() { throw `Incomplete Tuya DP header at ${offset}`; }
        let dp = payload[offset];
        let datatype = payload[offset + 1];
        let length = payload.read_uint16_be(offset + 2);
        offset += 4;
        if offset + length > payload.len() { throw `Incomplete Tuya DP${dp} at ${offset}`; }
        datapoints.push(#{ dp: dp, datatype: datatype, data: payload.extract(offset, length) });
        offset += length;
    }
    if datapoints.is_empty() { throw "No Tuya datapoints in segmented payload"; }
    datapoints
}

// the commands the responder sends for the message
fn send_later(meta, msg, commands) {
    store_put(meta, `moes_meter_send_${msg.endpoint}`, commands);
}

// moesMeterFzStart: a new transfer, the device is asked for its first fragment
fn segment_start(msg, meta) {
    let d = msg.data;
    if d.unk2 != 0xef00 || d.cmd != 2 || d.length < 2 || d.length > global::MAX_LENGTH { return (); }
    let now = date_now();
    let transfers = store_get(meta, global::TRANSFERS) ?? #{};
    for key in transfers.keys() {
        if now - transfers[key].started > 60000 { transfers.remove(key); }
    }
    transfers[`${msg.endpoint}:${d.seq}`] = #{ buffer: buffer::alloc(d.length), position: 0, started: now };
    store_put(meta, global::TRANSFERS, transfers);
    send_later(meta, msg, [
        ["zosungSendIRCode01", #{ zero: 0, seq: d.seq, length: d.length, unk1: d.unk1, unk2: d.unk2, unk3: d.unk3, cmd: d.cmd, unk4: d.unk4 }],
        ["zosungSendIRCode02", #{ seq: d.seq, position: 0, maxlen: global::CHUNK_LENGTH }],
    ]);
    ()
}

// moesMeterFzFragment: a fragment; the last one completes the payload, decoded with `table`
fn segment_fragment(msg, meta, table) {
    let d = msg.data;
    let key = `${msg.endpoint}:${d.seq}`;
    let transfers = store_get(meta, global::TRANSFERS) ?? #{};
    let transfer = transfers[key];
    if transfer == () { return (); }
    let part = d.msgpart;
    let crc = part.reduce(|sum, byte| (sum + byte) & 0xff, 0);
    // the device sometimes repeats a fragment already received
    if d.position < transfer.position { return (); }
    if d.position != transfer.position || part.is_empty() || transfer.position + part.len() > transfer.buffer.len() || crc != d.msgpartcrc {
        transfers.remove(key);
        store_put(meta, global::TRANSFERS, transfers);
        return ();
    }
    for i in 0..part.len() { transfer.buffer[transfer.position + i] = part[i]; }
    transfer.position += part.len();
    if transfer.position < transfer.buffer.len() {
        transfers[key] = transfer;
        store_put(meta, global::TRANSFERS, transfers);
        send_later(meta, msg, [["zosungSendIRCode02", #{ seq: d.seq, position: transfer.position, maxlen: global::CHUNK_LENGTH }]]);
        return ();
    }
    transfers.remove(key);
    store_put(meta, global::TRANSFERS, transfers);
    send_later(meta, msg, [["zosungSendIRCode04", #{ zero0: 0, seq: d.seq, zero1: 0 }]]);
    let datapoints = decode_packed_dps(transfer.buffer);
    let result = table.convert(#{ type: "commandDataReport",
        data: #{ seq: transfer.buffer.read_uint16_le(0), dpValues: datapoints } }, meta);
    if result == () || result.is_empty() { () } else { result }
}

// moesMeterSegments, the datapoints decoded with the definition's `tuya::datapoints` table
fn segments(table) {
    extend(#{
        from_zigbee: [
            #{ cluster: "zosungIRTransmit", types: ["commandZosungSendIRCode00"], convert: |msg, meta| segment_start(msg, meta) },
            #{ cluster: "zosungIRTransmit", types: ["commandZosungSendIRCode03Resp"],
               convert: |msg, meta| segment_fragment(msg, meta, table) },
            // moesMeterFzFinish
            #{ cluster: "zosungIRTransmit", types: ["commandZosungSendIRCode05Resp"], convert: |msg, meta| {
                let transfers = store_get(meta, global::TRANSFERS) ?? #{};
                transfers.remove(`${msg.endpoint}:${msg.data.seq}`);
                store_put(meta, global::TRANSFERS, transfers);
                ()
            } },
        ],
        responders: [#{
            cluster: "zosungIRTransmit",
            types: ["commandZosungSendIRCode00", "commandZosungSendIRCode03Resp"],
            respond: |msg, meta| {
                let key = `moes_meter_send_${msg.endpoint}`;
                let commands = store_get(meta, key) ?? [];
                store_clear(meta, key);
                commands.map(|c| zcl::command("zosungIRTransmit", c[0], c[1],
                    #{ endpoint: msg.endpoint, disable_default_response: true }))
            },
        }],
    })
}
