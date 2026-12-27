// EDFLab ZIGBEE_ERL — Linky meter TIC interface
// Port of the zigbee-herdsman-converters definition (src/devices/edflab.ts, "ZIGBEE_ERL").
//
// The meter's answers to the commands are published as JSON text in herdsman's key order
// (`toJson`, built here with `obj`), a snapshot and a day profile reassembled from their
// fragments in the device's store. `extended_status` (a 64-bit bitmap, herdsman's BigInt) is
// exact below 2^63; above, the value reaches the script as a float, without its lowest bits.

const DAY_COLORS = ["not_used", "blue", "white", "red"];
const PEAK_PRIOR_NOTICES = ["no_peak_planned", "peak_1_notice", "peak_2_notice", "peak_3_notice"];
const ON_PEAK_STATES = ["off_peak", "peak_1_in_progress", "peak_2_in_progress", "peak_3_in_progress"];
const SCHEDULE_TIME_REFERENCES = ["utc_time", "standard_time", "local_time"];
const SCHEDULE_TYPES = #{ "0": "linky_tariff_calendar", "255": "unspecified" };
const PROFILE_STATUSES = ["success", "undefined_interval_channel_requested", "interval_channel_not_supported",
    "invalid_end_time", "no_intervals_available"];
// Value 8 (1 minute) extends the historical ZCL enumeration, which stopped at 7
const PROFILE_INTERVAL_PERIODS = ["daily", "60_minutes", "30_minutes", "15_minutes", "10_minutes", "7_5_minutes",
    "5_minutes", "2_5_minutes", "1_minute"];
const SNAPSHOT_PAYLOAD_TYPES = #{
    "0": "tou_registers_delivered_with_billing", "1": "tou_registers_received_with_billing",
    "2": "block_tier_registers_delivered_with_billing", "3": "block_tier_registers_received_with_billing",
    "4": "tou_registers_delivered_no_billing", "5": "tou_registers_received_no_billing",
    "6": "block_tier_registers_delivered_no_billing", "7": "block_tier_registers_received_no_billing",
    "128": "data_unavailable",
};
const SNAPSHOT_CAUSES = ["general", "end_of_billing_period", "end_of_block_period", "change_of_tariff_information",
    "change_of_price_matrix", "change_of_block_thresholds", "change_of_calorific_value", "change_of_conversion_factor",
    "change_of_calendar", "critical_peak_pricing", "manually_triggered_from_client", "end_of_resolve_period",
    "change_of_tenancy", "change_of_supplier", "change_of_meter_mode", "debt_payment", "scheduled_snapshot",
    "ota_firmware_download"];
// Scheduled snapshot is bit 16, older firmwares numbered the ranks instead and report 16
const SCHEDULED_SNAPSHOT = 0x00010000;
const PROVIDER_ID = 0;
// The meter answers asynchronously and never sends a default response
const ASYNC_COMMAND = #{ disable_response: true, disable_default_response: true };
const ONE_JANUARY_2000 = 946684800000;
// JavaScript's `\s`, what `trimEnd()` removes
const SPACES = " \t\n\u000b\u000c\r\u00a0\u1680\u2000\u2001\u2002\u2003\u2004\u2005\u2006\u2007\u2008\u2009\u200a\u2028\u2029\u202f\u205f\u3000\ufeff";
// the key of an object kept in herdsman's key order (Rhai maps sort theirs)
const OBJ = "\u0001object";
// JavaScript's null, which JSON keeps (`()` is undefined, which an object leaves out)
const NULL = #{ "\u0001null": true };

// An object in insertion order: `pairs` is [[key, value], ..]; a `()` value is left out of its JSON
fn obj(pairs) { let o = #{}; o[global::OBJ] = pairs; o }

// `object.key = value`: in place when the key exists, else last
fn put(key, value) {
    let pairs = this[global::OBJ];
    for i in 0..pairs.len() {
        if pairs[i][0] == key { pairs[i][1] = value; this[global::OBJ] = pairs; return; }
    }
    pairs.push([key, value]);
    this[global::OBJ] = pairs;
}

// `object.key`
fn prop(o, key) {
    if type_of(o) != "map" || !(global::OBJ in o) { return (); }
    for p in o[global::OBJ] { if p[0] == key { return p[1]; } }
    ()
}

// JSON.stringify of objects, arrays, numbers and texts
fn to_json(v) {
    let t = type_of(v);
    if v == global::NULL { return "null"; }
    if t == "map" && global::OBJ in v {
        let parts = [];
        for p in v[global::OBJ] {
            if p[1] != () { parts.push(json_stringify(p[0]) + ":" + to_json(p[1])); }
        }
        return "{" + join(parts, ",") + "}";
    }
    if t == "array" {
        let parts = [];
        for x in v { parts.push(if x == () { "null" } else { to_json(x) }); }
        return "[" + join(parts, ",") + "]";
    }
    if t == "i64" || t == "f64" { return if js_number(v).is_finite() { js_string(v) } else { "null" }; }
    if t == "()" { return "null"; }
    json_stringify(v)
}

// `list[i] ?? `unknown_${i}``, also for a map keyed by number
fn name_of(names, i) {
    let name = if type_of(names) == "map" {
        names[js_text(i)]
    } else if type_of(i) == "i64" && i >= 0 && i < names.len() {
        names[i]
    } else {
        ()
    };
    if name == () { `unknown_${js_text(i)}` } else { name }
}

// `String(value)`: an octet string is its UTF-8 text
fn js_str(v) {
    if type_of(v) == "array" || type_of(v) == "blob" { return buffer::from(v).to_utf8(); }
    js_text(v)
}

// `String(value).replaceAll("\0", "").trimEnd()`
fn clean_text(v) {
    let text = js_str(v);
    text.replace("\u0000", "");
    while text.len() > 0 && global::SPACES.contains(text[text.len() - 1]) { text.pop(); }
    text
}

fn pad2(n) { let s = js_string(n); if s.len() < 2 { "0" + s } else { s } }

// zclUtcToText: seconds since 1 January 2000, as local Y-M-D HH:MM:SS
fn zcl_utc_text(seconds) {
    let value = js_number(seconds);
    if seconds == () || !value.is_finite() || value == 0.0 || value == 4294967295.0 { return "not_set"; }
    let iso = date_local_iso(global::ONE_JANUARY_2000 + value * 1000.0);
    iso.sub_string(0, 10) + " " + iso.sub_string(11, 8)
}

// nowAsZclUtc
fn now_zcl_utc() { math_round((date_now() - global::ONE_JANUARY_2000) / 1000.0) }

fn snapshot_cause_text(cause) {
    if cause == () { return (); }
    let value = js_number(cause);
    if !value.is_finite() { return (); }
    let causes = global::SNAPSHOT_CAUSES;
    if value < causes.len() {
        return if value >= 0.0 && value.fraction() == 0.0 { causes[value.to_int()] } else { () };
    }
    let bits = js_int(value);
    let names = [];
    for bit in 0..32 {
        if ((bits >> bit) & 1) == 1 { names.push(if bit < causes.len() { causes[bit] } else { `bit_${bit}` }); }
    }
    if names.is_empty() { `unknown_${js_string(value)}` } else { join(names, ", ") }
}

// readSummation: 0xFFFFFFFFFFFF means not available
fn read_summation(buffer, offset) {
    let value = buffer.read_uint_le(offset, 6);
    if value == 0xffffffffffff { global::NULL } else { value }
}

// parseSnapshotSubPayload: types 0 and 1 insert the billed amounts between the register and the tier count
fn parse_sub_payload(payload_type, buffer) {
    if payload_type == 128 { return obj([["available", false]]); }
    if buffer.len() == 0 { return (); }
    let with_billing = payload_type == 0 || payload_type == 1;
    if !with_billing && payload_type != 4 && payload_type != 5 { return (); }
    if buffer.len() < (if with_billing { 24 } else { 7 }) { return (); }
    let result = obj([["current_summation", read_summation(buffer, 0)]]);
    let offset = 6;
    if with_billing {
        result.put("bill_to_date", buffer.read_uint32_le(offset));
        result.put("bill_to_date_time_text", zcl_utc_text(buffer.read_uint32_le(offset + 4)));
        result.put("projected_bill", buffer.read_uint32_le(offset + 8));
        result.put("projected_bill_time_text", zcl_utc_text(buffer.read_uint32_le(offset + 12)));
        result.put("bill_trailing_digit", buffer.read_uint8(offset + 16) >> 4);
        offset += 17;
    }
    let tiers = buffer.read_uint8(offset);
    offset += 1;
    result.put("number_of_tiers_in_use", tiers);
    let sums = [];
    for i in 0..tiers {
        sums.push(if offset + i * 6 + 6 <= buffer.len() { read_summation(buffer, offset + i * 6) } else { global::NULL });
    }
    result.put("tier_summation", sums);
    result
}

// parseDayScheduleEntries: 4 bytes each, the start time on 16 bits, the tariff register and the switch states on 8
fn parse_day_entries(buffer) {
    let entries = [];
    if buffer == () { return entries; }
    let offset = 0;
    while offset + 4 <= buffer.len() {
        let minutes = buffer.read_uint16_le(offset);
        let switches = buffer.read_uint8(offset + 3);
        let states = [];
        for i in 0..8 { states.push(((switches >> i) & 1) == 1); }
        entries.push(obj([
            ["start_time", `${pad2(minutes / 60)}:${pad2(minutes % 60)}`],
            ["register_tier", buffer.read_uint8(offset + 2)],
            ["auxiliary_load_switch_state", switches],
            ["auxiliary_switches", states],
        ]));
        offset += 4;
    }
    entries
}

// The values of a map of fragments, by index
fn in_order(fragments) {
    let indexes = [];
    for k in fragments.keys() { indexes.push(js_number(k)); }
    indexes.sort();
    indexes.map(|i| fragments[js_string(i)])
}

// One snapshot comes as one command per direction, the delivered one being split in up to three
// fragments. A split may fall inside a 48 bit register, so fragments are reassembled before
// decoding. The identifier does not tell snapshots apart on older firmwares, so a direction
// filled twice means a new snapshot.
fn publish_snapshot(msg, meta) {
    let d = msg.data;
    let expected = if d.totalNumberOfCommands == () { 1 } else { d.totalNumberOfCommands };
    let key = `${js_text(d.id)}|${js_text(d.payloadType)}`;
    let all = store_get(meta, "edflab_snapshot_fragments", #{});
    let fragments = if key in all { all[key] } else { #{} };
    let index = if d.commandIndex == () { 0 } else { d.commandIndex };
    fragments[js_text(index)] = if d.subPayload == () { [] } else { d.subPayload };
    all[key] = fragments;
    if fragments.len() < js_number(expected) {
        store_put(meta, "edflab_snapshot_fragments", all);
        return ();
    }
    all.remove(key);
    let sub_payload = [];
    for part in in_order(fragments) { sub_payload += part; }
    let payload_type = num_or_nan(d.payloadType);
    let section = if payload_type == 128.0 { "unavailable" } else if payload_type % 2.0 == 0.0 { "delivered" } else { "received" };
    let previous = store_get(meta, "edflab_snapshot");
    let continues = previous != () && prop(previous, "id") == d.id && prop(previous, section) == ();
    let snapshot = if continues { previous } else {
        obj([["id", d.id], ["time", d.time], ["time_text", zcl_utc_text(d.time)],
             ["total_snapshots_found", d.totalSnapshotsFound], ["cause", snapshot_cause_text(d.cause)]])
    };
    // a new snapshot drops what is left of another
    if !continues { all = #{}; }
    store_put(meta, "edflab_snapshot_fragments", all);
    let part = obj([["payload_type", name_of(global::SNAPSHOT_PAYLOAD_TYPES, d.payloadType)], ["fragments", expected]]);
    let parsed = parse_sub_payload(d.payloadType, sub_payload);
    if parsed != () {
        for p in parsed[global::OBJ] { part.put(p[0], p[1]); }
    }
    part.put("sub_payload_hex", if sub_payload.len() > 0 { buffer::from(sub_payload).to_hex() } else { () });
    snapshot.put(section, part);
    let received = 0;
    for name in ["delivered", "received", "unavailable"] {
        let fragments_of = prop(prop(snapshot, name), "fragments");
        received += if fragments_of == () { 0 } else { fragments_of };
    }
    snapshot.put("commands_received", received);
    store_put(meta, "edflab_snapshot", snapshot);
    #{ snapshot_data: to_json(snapshot) }
}

fn num_or_nan(v) { if v == () { js_number("x") } else { js_number(v) } }

fn publish_day_profile(msg, meta) {
    let d = msg.data;
    let key = `${js_text(d.dayId)}|${js_text(d.issuerEventId)}`;
    let all = store_get(meta, "edflab_day_profile_fragments", #{});
    let fragments = if key in all { all[key] } else { #{} };
    fragments[js_text(d.commandIndex)] = parse_day_entries(d.dayScheduleEntries);
    all[key] = fragments;
    if d.totalNumberOfCommands != () && fragments.len() < js_number(d.totalNumberOfCommands) {
        store_put(meta, "edflab_day_profile_fragments", all);
        return ();
    }
    all.remove(key);
    store_put(meta, "edflab_day_profile_fragments", all);
    let entries = [];
    for part in in_order(fragments) { entries += part; }
    #{ day_profile_data: to_json(obj([
        ["issuer_event_id", d.issuerEventId], ["day_id", d.dayId],
        ["schedule_type", name_of(global::SCHEDULE_TYPES, d.scheduleType)],
        ["total_number_of_schedule_entries", d.totalNumberOfScheduleEntries], ["entries", entries],
    ])) }
}

fn fz_command(cluster, type_, convert) {
    #{ cluster: cluster, types: [type_], convert: convert }
}

fn fz_commands() {
    [
        fz_command("seMetering", "commandGetProfileRsp", |msg, meta| {
            let d = msg.data;
            #{ profile_data: to_json(obj([
                ["end_time", d.endTime], ["end_time_text", zcl_utc_text(d.endTime)],
                ["status", name_of(global::PROFILE_STATUSES, d.status)],
                ["interval_period", name_of(global::PROFILE_INTERVAL_PERIODS, d.profileIntervalPeriod)],
                ["number_of_periods_delivered", d.numberOfPeriodsDelivered], ["intervals", d.intervals],
            ])) }
        }),
        fz_command("seMetering", "commandGetSampledDataRsp", |msg, meta| {
            let d = msg.data;
            #{ sampled_data: to_json(obj([
                ["id", d.id], ["start_time", d.startTime], ["start_time_text", zcl_utc_text(d.startTime)],
                ["type", d.type], ["request_interval", d.requestInterval], ["number_of_samples", d.numberOfSamples],
                ["samples", d.samples],
            ])) }
        }),
        fz_command("seMetering", "commandPublishSnapshot", |msg, meta| publish_snapshot(msg, meta)),
        fz_command("dailySchedule", "commandPublishSchedule", |msg, meta| {
            let d = msg.data;
            #{ schedule_data: to_json(obj([
                ["issuer_event_id", d.issuerEventId], ["schedule_id", d.scheduleId], ["day_id", d.dayId],
                ["start_time", d.startTime], ["start_time_text", zcl_utc_text(d.startTime)],
                ["schedule_type", name_of(global::SCHEDULE_TYPES, d.scheduleType)],
                ["schedule_time_reference", name_of(global::SCHEDULE_TIME_REFERENCES, d.scheduleTimeReference)],
                ["schedule_name", js_str(d.scheduleName)],
            ])) }
        }),
        fz_command("dailySchedule", "commandPublishDayProfile", |msg, meta| publish_day_profile(msg, meta)),
        fz_command("dailySchedule", "commandCancelSchedule", |msg, meta| {
            #{ schedule_cancellation: to_json(obj([
                ["schedule_id", msg.data.scheduleId], ["schedule_type", name_of(global::SCHEDULE_TYPES, msg.data.scheduleType)],
            ])) }
        }),
        fz_command("dailySchedule", "commandCancelAllSchedules", |msg, meta| {
            #{ schedule_cancellation: to_json(obj([["cancelled", "all_schedules"]])) }
        }),
        fz_command("seMessaging", "commandDisplayMessage", |msg, meta| {
            let d = msg.data;
            #{ message_data: to_json(obj([
                ["message_id", d.messageId], ["message_control", d.messageControl],
                ["start_time", d.startTime], ["start_time_text", zcl_utc_text(d.startTime)],
                // null is the invalid 16-bit value, meaning an unbounded display duration
                ["duration_in_minutes", if d.durationInMinutes == () { "unlimited" } else { d.durationInMinutes }],
                ["message", clean_text(d.message)],
            ])) }
        }),
        fz_command("seMessaging", "commandCancelMessage", |msg, meta| {
            #{ message_data: to_json(obj([
                ["message_id", msg.data.messageId], ["message_control", msg.data.messageControl], ["cancelled", true],
            ])) }
        }),
    ]
}

// `request.x ?? fallback` of a `/set` value (a value that isn't an object has no fields)
fn field(request, key, fallback) {
    let v = if type_of(request) == "map" { request[key] } else { () };
    if v == () { fallback } else { v }
}

fn tz_command(key, cluster, command, payload) {
    #{ key: [key], convert_set: |key, value, meta| [zcl::command(cluster, command, payload.call(value), global::ASYNC_COMMAND)] }
}

fn tz_commands() {
    [
        tz_command("get_profile", "seMetering", "getProfile", |r| #{
            intervalChannel: field(r, "interval_channel", 0), endTime: field(r, "end_time", now_zcl_utc()),
            numberOfPeriods: field(r, "number_of_periods", 1) }),
        tz_command("get_snapshot", "seMetering", "getSnapshot", |r| #{
            earliestStartTime: field(r, "earliest_start_time", 0), latestEndTime: field(r, "latest_end_time", now_zcl_utc()),
            offset: field(r, "offset", 0), cause: field(r, "cause", global::SCHEDULED_SNAPSHOT) }),
        tz_command("get_sampled_data", "seMetering", "getSampledData", |r| #{
            sampleId: field(r, "sample_id", 0), earliestSampleTime: field(r, "earliest_sample_time", 0),
            type: field(r, "type", 4), numberOfSamples: field(r, "number_of_samples", 22) }),
        tz_command("get_schedule", "dailySchedule", "getSchedule", |r| #{
            providerId: field(r, "provider_id", global::PROVIDER_ID), earliestStartTime: field(r, "earliest_start_time", 0),
            minIssuerEventId: field(r, "min_issuer_event_id", 0xffffffff), numberOfSchedules: field(r, "number_of_schedules", 1),
            scheduleType: field(r, "schedule_type", 0) }),
        tz_command("get_day_profile", "dailySchedule", "getDayProfile", |r| #{
            providerId: field(r, "provider_id", global::PROVIDER_ID), dayId: field(r, "day_id", 0) }),
        tz_command("get_schedule_cancellation", "dailySchedule", "getScheduleCancellation", |r| #{}),
        tz_command("get_last_message", "seMessaging", "getLastMessage", |r| #{}),
        tz_command("confirm_message", "seMessaging", "messageConfirmation", |r| #{
            messageId: field(r, "message_id", 0), confirmationTime: field(r, "confirmation_time", now_zcl_utc()) }),
    ]
}

fn feature(name, description) { e::numeric(name, access::SET).with_description(description) }

fn command_exposes() {
    [
        e::composite("get_profile", "get_profile", access::SET)
            .with_description("Requests the load curve. The answer is published in profile_data.")
            .with_feature(feature("interval_channel", "0 is delivered, 1 is received"))
            .with_feature(feature("end_time", "End timestamp, in seconds since 1 January 2000"))
            .with_feature(feature("number_of_periods", "Number of periods requested")),
        e::composite("get_snapshot", "get_snapshot", access::SET)
            .with_description("Requests a billing snapshot. The answer is published in snapshot_data.")
            .with_feature(feature("earliest_start_time", "Earliest timestamp, in seconds since 1 January 2000"))
            .with_feature(feature("latest_end_time", "Latest timestamp, in seconds since 1 January 2000"))
            .with_feature(feature("offset", "Rank of the wanted snapshot, 0 is the most recent"))
            .with_feature(feature("cause", "Cause bitmap, 65536 is a scheduled snapshot, 4294967295 requests them all")),
        e::composite("get_sampled_data", "get_sampled_data", access::SET)
            .with_description("Requests measurement samples. The answer is published in sampled_data.")
            .with_feature(feature("sample_id", "Identifier of the sample set"))
            .with_feature(feature("earliest_sample_time", "Earliest timestamp, in seconds since 1 January 2000"))
            .with_feature(feature("type", "Sample type, 4 is instantaneous demand"))
            // 23 samples no longer fit in a single APS frame
            .with_feature(feature("number_of_samples", "Number of samples requested, 22 at most")),
        e::composite("get_schedule", "get_schedule", access::SET)
            .with_description("Requests the tariff calendar. The answer is published in schedule_data.")
            .with_feature(feature("earliest_start_time", "Earliest timestamp, in seconds since 1 January 2000"))
            .with_feature(feature("min_issuer_event_id", "Minimum issuer event identifier"))
            // The ERL rejects 0, which the specification defines as "all schedules"
            .with_feature(feature("number_of_schedules", "1 is the current calendar, 2 the current and the next one"))
            .with_feature(feature("schedule_type", "0 is the Linky tariff calendar")),
        e::composite("get_day_profile", "get_day_profile", access::SET)
            .with_description("Requests the profile of one day. The answer is published in day_profile_data.")
            .with_feature(feature("day_id", "Day identifier, obtained through get_schedule")),
        e::enum_("get_schedule_cancellation", access::SET, ["send"]).with_description("Requests the last schedule cancellation"),
        e::enum_("get_last_message", access::SET, ["send"]).with_description("Requests the last message broadcast by the distributor"),
        e::composite("confirm_message", "confirm_message", access::SET)
            .with_description("Acknowledges a displayed message")
            .with_feature(feature("message_id", "Identifier of the message to confirm"))
            .with_feature(feature("confirmation_time", "Confirmation timestamp, in seconds since 1 January 2000")),
        e::text("profile_data", access::STATE).with_description("Last answer to get_profile"),
        e::text("snapshot_data", access::STATE).with_description("Last snapshot received"),
        e::text("sampled_data", access::STATE).with_description("Last samples received"),
        e::text("schedule_data", access::STATE).with_description("Last tariff calendar received"),
        e::text("day_profile_data", access::STATE).with_description("Last day profile received"),
        e::text("schedule_cancellation", access::STATE).with_description("Last schedule cancellation received"),
        e::text("message_data", access::STATE).with_description("Last message received from the distributor"),
    ]
}

// A 64 bit value as 16 hexadecimal digits (`BigInt(value).toString(16).padStart(16, "0")`)
fn hex64(v) {
    let high = 0;
    let low = 0;
    if type_of(v) == "i64" {
        high = (v >> 32) & 0xffffffff;
        low = v & 0xffffffff;
    } else {
        let f = js_number(v);
        let h = (f / 4294967296.0).floor();
        high = h.to_int();
        low = (f - h * 4294967296.0).to_int();
    }
    let pad8 = |s| { let t = s; while t.len() < 8 { t = "0" + t; } t };
    pad8.call(js_string(high, 16)) + pad8.call(js_string(low, 16))
}

// herdsman's `numeric(name, cluster, attribute, description, unit)`: read on configure and with /get
fn numeric_of(name, cluster, attribute, description, unit) {
    let args = #{ name: name, cluster: cluster, attribute: attribute, description: description, access: "STATE_GET", reporting: false };
    if unit != () { args.unit = unit; }
    numeric(args)
}

// herdsman's `text(..)`: octet strings are padded with null bytes or spaces
fn text_of(name, cluster, attribute, description) {
    [
        without_from_zigbee(text(#{ name: name, cluster: cluster, attribute: attribute, description: description, access: "STATE_GET" })),
        extend(#{ from_zigbee: [#{ cluster: cluster, types: ["attributeReport", "readResponse"], convert: |msg, meta| {
            let value = msg.data[attribute];
            if value == () { return (); }
            let result = #{};
            result[name] = clean_text(value);
            result
        } }] }),
    ]
}

// herdsman's `timestamp(..)`: ZCL timestamps count from 1 January 2000, so a readable form is
// published next to the raw value
fn timestamp_of(name, cluster, attribute, description) {
    [
        without_from_zigbee(numeric(#{ name: name, cluster: cluster, attribute: attribute, description: description, unit: "s", access: "STATE_GET", reporting: false })),
        extend(#{
            exposes: [e::text(`${name}_text`, access::STATE).with_description(`${description}, as Y-M-D HH:MM:SS`)],
            from_zigbee: [#{ cluster: cluster, types: ["attributeReport", "readResponse"], convert: |msg, meta| {
                let value = msg.data[attribute];
                if value == () { return (); }
                let result = #{};
                result[name] = value;
                result[`${name}_text`] = zcl_utc_text(value);
                result
            } }],
        }),
    ]
}

let extends = [
        custom_cluster("seMetering", 1794, #{ "numberOfTiersInUse": #{ id: 35, type: 32 }, "linkyModeOfOperation": #{ id: 521, type: 48 }, "currentDayMaxDemandDelivered": #{ id: 1117, type: 37 }, "currentDayMaxDemandReceived": #{ id: 1119, type: 37 }, "previousDayMaxDemandDelivered": #{ id: 1121, type: 37 }, "previousDayMaxDemandReceived": #{ id: 1123, type: 37 }, "currentReactiveSummationQ1": #{ id: 3333, type: 37 }, "currentReactiveSummationQ2": #{ id: 3334, type: 37 }, "currentReactiveSummationQ3": #{ id: 3335, type: 37 }, "currentReactiveSummationQ4": #{ id: 3336, type: 37 }, "serviceDisconnectReason": #{ id: 520, type: 48 }, "currentDayMaxDemandDeliveredTime": #{ id: 1118, type: 226 }, "currentDayMaxDemandReceivedTime": #{ id: 1120, type: 226 }, "previousDayMaxDemandDeliveredTime": #{ id: 1122, type: 226 }, "previousDayMaxDemandReceivedTime": #{ id: 1124, type: 226 } }, #{ commands_response: #{ "publishSnapshot": #{ id: 6, parameters: [#{ "name": "id", "type": 35 }, #{ "name": "time", "type": 226 }, #{ "name": "totalSnapshotsFound", "type": 32 }, #{ "name": "commandIndex", "type": 32 }, #{ "name": "totalNumberOfCommands", "type": 32 }, #{ "name": "cause", "type": 27 }, #{ "name": "payloadType", "type": 48 }, #{ "name": "subPayload", "type": 1008 }] } } }),
        custom_cluster("dailySchedule", 1805, #{ "auxSwitch1Label": #{ id: 0, type: 65, write: true }, "auxSwitch2Label": #{ id: 1, type: 65, write: true }, "auxSwitch3Label": #{ id: 2, type: 65, write: true }, "auxSwitch4Label": #{ id: 3, type: 65, write: true }, "auxSwitch5Label": #{ id: 4, type: 65, write: true }, "auxSwitch6Label": #{ id: 5, type: 65, write: true }, "auxSwitch7Label": #{ id: 6, type: 65, write: true }, "auxSwitch8Label": #{ id: 7, type: 65, write: true }, "currentAuxiliaryLoadSwitchState": #{ id: 256, type: 24 }, "currentDeliveredTier": #{ id: 257, type: 48 }, "currentTierLabel": #{ id: 258, type: 65 }, "linkyPeakPeriodStatus": #{ id: 259, type: 24 }, "peakStartTime": #{ id: 260, type: 226 }, "peakEndTime": #{ id: 261, type: 226 }, "currentTariffLabel": #{ id: 262, type: 65 } }, #{ commands: #{ "getSchedule": #{ id: 0, parameters: [#{ "name": "providerId", "type": 35 }, #{ "name": "earliestStartTime", "type": 226 }, #{ "name": "minIssuerEventId", "type": 35 }, #{ "name": "numberOfSchedules", "type": 32 }, #{ "name": "scheduleType", "type": 48 }] }, "getDayProfile": #{ id: 1, parameters: [#{ "name": "providerId", "type": 35 }, #{ "name": "dayId", "type": 33 }] }, "getScheduleCancellation": #{ id: 5, parameters: [] } }, commands_response: #{ "publishSchedule": #{ id: 0, parameters: [#{ "name": "providerId", "type": 35 }, #{ "name": "issuerEventId", "type": 35 }, #{ "name": "scheduleId", "type": 35 }, #{ "name": "dayId", "type": 33 }, #{ "name": "startTime", "type": 226 }, #{ "name": "scheduleType", "type": 48 }, #{ "name": "scheduleTimeReference", "type": 32 }, #{ "name": "scheduleName", "type": 65 }] }, "publishDayProfile": #{ id: 1, parameters: [#{ "name": "providerId", "type": 35 }, #{ "name": "issuerEventId", "type": 35 }, #{ "name": "dayId", "type": 33 }, #{ "name": "totalNumberOfScheduleEntries", "type": 32 }, #{ "name": "commandIndex", "type": 32 }, #{ "name": "totalNumberOfCommands", "type": 32 }, #{ "name": "scheduleType", "type": 48 }, #{ "name": "dayScheduleEntries", "type": 1008 }] }, "cancelSchedule": #{ id: 5, parameters: [#{ "name": "providerId", "type": 35 }, #{ "name": "scheduleId", "type": 35 }, #{ "name": "scheduleType", "type": 48 }] }, "cancelAllSchedules": #{ id: 6, parameters: [] } } }),
        custom_cluster("seMessaging", 1795, #{  }, #{ commands: #{ "getLastMessage": #{ id: 0, parameters: [] }, "messageConfirmation": #{ id: 1, parameters: [#{ "name": "messageId", "type": 35 }, #{ "name": "confirmationTime", "type": 226 }] } }, commands_response: #{ "displayMessage": #{ id: 0, parameters: [#{ "name": "messageId", "type": 35 }, #{ "name": "messageControl", "type": 24 }, #{ "name": "startTime", "type": 226 }, #{ "name": "durationInMinutes", "type": 33 }, #{ "name": "message", "type": 65 }] }, "cancelMessage": #{ id: 1, parameters: [#{ "name": "messageId", "type": 35 }, #{ "name": "messageControl", "type": 24 }] } } }),
    on_off(#{ power_on_behavior: false }),
    identify(),
];
// Meter identification
extends += text_of("pod", "seMeterIdentification", "pod", "Point of delivery identifier (PRM)");
extends += text_of("company_name", "seMeterIdentification", "companyName", "Name of the energy supplier");
extends += text_of("meter_serial_number", "seMetering", "meterSerialNumber", "Meter serial number");
extends += text_of("site_id", "seMetering", "siteId", "Site identifier");
extends += text_of("module_serial_number", "seMetering", "moduleSerialNumber", "Module serial number");
extends += text_of("meter_model", "seMeterIdentification", "model", "Meter model");
extends.push(numeric_of("meter_type_id", "seMeterIdentification", "meterTypeId", "Consumer or producer", ()));
extends.push(numeric_of("data_quality_id", "seMeterIdentification", "dataQualityId", "Quality of the transmitted data", ()));
extends.push(numeric_of("status", "seMetering", "status", "Meter status flags", ()));
extends.push(numeric_of("service_disconnect_reason", "seMetering", "serviceDisconnectReason", "Service disconnect reason", ()));
extends.push(numeric_of("measurement_type", "haElectricalMeasurement", "measurementType", "Single-phase or three-phase", ()));
extends.push(numeric_of("available_power", "seMeterIdentification", "availablePower", "Subscribed power", "VA"));
extends.push(numeric_of("power_threshold", "seMeterIdentification", "powerThreshold", "Cut-off power", "VA"));
extends.push(numeric_of("linky_mode_of_operation", "seMetering", "linkyModeOfOperation", "TIC mode: 0 is historique, 1 is standard", ()));
// Tariff
extends += text_of("current_tariff_label", "dailySchedule", "currentTariffLabel", "Name of the tariff plan");
extends += text_of("current_tier_label", "dailySchedule", "currentTierLabel", "Name of the tariff register in use");
extends.push(numeric_of("current_delivered_tier", "dailySchedule", "currentDeliveredTier", "Tariff register currently in use", ()));
extends.push(numeric_of("active_register_tier_delivered", "seMetering", "activeRegisterTierDelivered", "Active delivered tariff register", ()));
extends += timestamp_of("peak_start_time", "dailySchedule", "peakStartTime", "Start of the mobile peak");
extends += timestamp_of("peak_end_time", "dailySchedule", "peakEndTime", "End of the mobile peak");
extends.push(numeric_of("number_of_tiers_in_use", "seMetering", "numberOfTiersInUse", "Number of tariff registers in use", ()));
extends.push(numeric_of("linky_peak_period_status", "dailySchedule", "linkyPeakPeriodStatus", "Tempo colour and mobile peak status", ()));
// peakPeriodStatus
extends.push(extend(#{
    exposes: [
        e::text("current_day_color", access::STATE).with_description("Tempo colour of the current day"),
        e::text("next_day_color", access::STATE).with_description("Tempo colour of the next day"),
        e::text("peak_period_prior_notice", access::STATE).with_description("Mobile peak prior notice"),
        e::text("on_peak", access::STATE).with_description("Mobile peak in progress"),
    ],
    from_zigbee: [#{ cluster: "dailySchedule", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
        let status = msg.data.linkyPeakPeriodStatus;
        if status == () { return (); }
        let s = js_int(status);
        #{
            current_day_color: global::DAY_COLORS[s & 3],
            next_day_color: global::DAY_COLORS[(s >> 2) & 3],
            peak_period_prior_notice: global::PEAK_PRIOR_NOTICES[(s >> 4) & 3],
            on_peak: global::ON_PEAK_STATES[(s >> 6) & 3],
        }
    } }],
}));
extends.push(numeric_of("current_auxiliary_load_switch_state", "dailySchedule", "currentAuxiliaryLoadSwitchState", "State of the auxiliary load switches", ()));
for i in 1..9 {
    extends += text_of(`aux_switch${i}_label`, "dailySchedule", `auxSwitch${i}Label`, `Label of auxiliary load switch ${i}`);
}
// Energy
extends.push(numeric_of("current_summ_delivered", "seMetering", "currentSummDelivered", "Total delivered energy", "Wh"));
extends.push(numeric_of("current_summ_received", "seMetering", "currentSummReceived", "Total received energy", "Wh"));
for i in 1..7 {
    extends.push(numeric_of(`current_tier${i}_summ_delivered`, "seMetering", `currentTier${i}SummDelivered`, `Delivered energy, register ${i}`, "Wh"));
}
for i in 1..5 {
    extends.push(numeric_of(`current_reactive_summation_q${i}`, "seMetering", `currentReactiveSummationQ${i}`, `Reactive energy, quadrant ${i}`, "varh"));
}
// Demand
extends.push(numeric_of("instantaneous_demand", "seMetering", "instantaneousDemand", "Instantaneous active power", "W"));
extends.push(numeric_of("current_day_max_demand_delivered", "seMetering", "currentDayMaxDemandDelivered", "Maximum delivered power of the current day", "W"));
extends += timestamp_of("current_day_max_demand_delivered_time", "seMetering", "currentDayMaxDemandDeliveredTime", "Timestamp of the current day maximum delivered power");
extends.push(numeric_of("current_day_max_demand_received", "seMetering", "currentDayMaxDemandReceived", "Maximum received power of the current day", "W"));
extends += timestamp_of("current_day_max_demand_received_time", "seMetering", "currentDayMaxDemandReceivedTime", "Timestamp of the current day maximum received power");
extends.push(numeric_of("previous_day_max_demand_delivered", "seMetering", "previousDayMaxDemandDelivered", "Maximum delivered power of the previous day", "W"));
extends += timestamp_of("previous_day_max_demand_delivered_time", "seMetering", "previousDayMaxDemandDeliveredTime", "Timestamp of the previous day maximum delivered power");
extends.push(numeric_of("previous_day_max_demand_received", "seMetering", "previousDayMaxDemandReceived", "Maximum received power of the previous day", "W"));
extends += timestamp_of("previous_day_max_demand_received_time", "seMetering", "previousDayMaxDemandReceivedTime", "Timestamp of the previous day maximum received power");
// Electrical measurements
extends.push(numeric_of("total_active_power", "haElectricalMeasurement", "totalActivePower", "Total active power", "W"));
extends.push(numeric_of("total_apparent_power", "haElectricalMeasurement", "totalApparentPower", "Total apparent power", "VA"));
for phase in [["", "", "A"], ["PhB", "_ph_b", "B"], ["PhC", "_ph_c", "C"]] {
    let zcl = phase[0];
    let suffix = phase[1];
    let label = `phase ${phase[2]}`;
    extends.push(numeric_of(`active_power${suffix}`, "haElectricalMeasurement", `activePower${zcl}`, `Active power, ${label}`, "W"));
    extends.push(numeric_of(`apparent_power${suffix}`, "haElectricalMeasurement", `apparentPower${zcl}`, `Apparent power, ${label}`, "VA"));
    extends.push(numeric_of(`rms_current${suffix}`, "haElectricalMeasurement", `rmsCurrent${zcl}`, `Current, ${label}`, "A"));
    extends.push(numeric_of(`rms_voltage${suffix}`, "haElectricalMeasurement", `rmsVoltage${zcl}`, `Voltage, ${label}`, "V"));
}
// Meter clock
extends += timestamp_of("time", "genTime", "time", "Meter time");
extends += timestamp_of("standard_time", "genTime", "standardTime", "Standard time");
extends += timestamp_of("local_time", "genTime", "localTime", "Local time of the meter");
extends += timestamp_of("last_set_time", "genTime", "lastSetTime", "Last time the meter clock was set");
extends += timestamp_of("valid_until_time", "genTime", "validUntilTime", "End of validity of the time");
extends += timestamp_of("dst_start", "genTime", "dstStart", "Start of daylight saving time");
extends += timestamp_of("dst_end", "genTime", "dstEnd", "End of daylight saving time");
extends.push(numeric_of("time_status", "genTime", "timeStatus", "Time synchronisation flags", ()));
extends.push(numeric_of("time_zone", "genTime", "timeZone", "Time zone offset", "s"));
extends.push(numeric_of("dst_shift", "genTime", "dstShift", "Offset applied during daylight saving time", "s"));
// writeTimeDailyUtc: the ERL expects UTC (writeTimeDaily writes local time) and stops answering
// when its time is not set. Only needed in TIC historique mode (0), in TIC standard mode the
// meter maintains its own clock.
extends.push(extend(#{
    options: [e::numeric("time_sync_poll_interval", access::SET).with_unit("s").with_value_min(0)
        .with_description("Interval between two meter time synchronisations. 0 disables the synchronisation.")],
    poll: #{ interval: 86400, option: "time_sync_poll_interval", actions: [zcl::computed(|meta| {
        let endpoint = meta.device.get_endpoint(1);
        if endpoint == () { throw "TypeError: Cannot read properties of undefined (reading 'getClusterAttributeValue')"; }
        if cluster_attribute_value(endpoint, "seMetering", "linkyModeOfOperation") != 0 { return []; }
        [zcl::write("genTime", [["time", now_zcl_utc()]], #{ endpoint: 1 })]
    })] },
}));
// extendedStatus: a 64 bit bitmap goes out as a hex string
extends.push(extend(#{
    exposes: [e::text("extended_status", access::STATE_GET).with_description("Extended meter status flags, as hexadecimal")],
    from_zigbee: [#{ cluster: "seMetering", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
        let value = msg.data.extendedStatus;
        if value == () { return (); }
        #{ extended_status: "0x" + hex64(value) }
    } }],
    to_zigbee: [#{ key: ["extended_status"], convert_get: |key, meta| [zcl::read("seMetering", ["extendedStatus"])] }],
}));
// commands: the meter answers asynchronously and never sends a default response, so both waits
// are disabled (herdsman would otherwise fail the command after ten seconds)
extends.push(extend(#{ exposes: command_exposes(), from_zigbee: fz_commands(), to_zigbee: tz_commands() }));

device(#{
    zigbee_model: ["ZIGBEE_ERL"],
    model: "ZIGBEE_ERL",
    vendor: "EDFLab",
    description: "Linky meter TIC interface",
    extend: extends,
});
