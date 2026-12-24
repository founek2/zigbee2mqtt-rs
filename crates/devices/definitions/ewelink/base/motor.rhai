// The curtain motor extends of herdsman's lib/ewelink.ts (`ewelinkMotorReverse`, `ewelinkMotorMode`,
// `ewelinkMotorClbByPosition`, `ewelinkReportMotorInfo`, `ewelinkMotorSpeed`). The motors speak a
// private protocol (Dooya, Raex or AK, picked by the model) carried as the `data` of a custom
// cluster's command; their answers arrive as raw frames of that cluster, the protocol's bytes
// after the 3 bytes of the ZCL header. Scripts use them with `import "motor";`.

fn dooya_models() { ["CK-MG22-Z310EE07DOOYA-01(7015)", "MYDY25Z-1", "CK-MG22-JLDJ-01(7015)"] }
// The models of the Dooya protocol in `privateReportMotorInfo` and `privateMotorSpeed`
fn dooya_info_models() { dooya_models() + ["Grandekor Smart Curtain Grandekor"] }
fn raex_models() { ["MYRX25Z-1"] }
fn ak_models() { ["AM25B-1-25-ES-E-Z", "ZM25-EAZ", "AM25C-1-25-ES-E-Z"] }

// Byte `i` of the protocol's payload (`msg.data.subarray(3)`), `()` past its end as JavaScript's
// `undefined`
fn byte_at(raw, i) {
    let i = i + 3;
    if i < raw.len() { raw[i] } else { () }
}

// herdsman's `findKeyByValue` / the loops over `Object.entries(mapping)`: the first name whose
// value is `value`
fn key_of(pairs, value) {
    for pair in pairs {
        if value != () && pair[1] == value { return pair[0]; }
    }
    ()
}

// A mapped value as herdsman writes it into the LIST_UINT8: `undefined` (a name the mapping
// lacks) is written by Node's `writeUInt8` as 0
fn mapped(pairs, value) { key_value(pairs, value) ?? 0 }

fn key_value(pairs, name) {
    for pair in pairs {
        if pair[0] == name { return pair[1]; }
    }
    ()
}

fn send(cluster, command, data) { zcl::command(cluster, command, #{ data: data }) }

fn uncalibrated() { #{ open: "uncalibrated", close: "uncalibrated", other: "uncalibrated" } }

// ewelinkMotorReverse: windowCoveringMode bit 0
fn reverse() {
    extend(#{
        exposes: [e::enum_("motor_direction", access::STATE_SET, ["forward", "reverse"]).with_description("Set the motor direction")],
        from_zigbee: [#{ cluster: "closuresWindowCovering", types: ["attributeReport", "readResponse"], options: [e::invert_cover()],
            convert: |msg, meta| {
                if !("windowCoveringMode" in msg.data) { return (); }
                #{ motor_direction: if (msg.data.windowCoveringMode & 1) > 0 { "reverse" } else { "forward" } }
            } }],
        to_zigbee: [#{ key: ["motor_direction"],
            convert_set: |key, value, meta| {
                // anything else leaves windowCoveringMode undefined, which herdsman writes as 0
                let mode = if value == "reverse" { 1 } else { 0 };
                #{ actions: [zcl::write("closuresWindowCovering", [["windowCoveringMode", mode]])], state: #{ motor_direction: value } }
            } }],
    })
}

// privateMotorClbByPosition
fn calibration(cluster, command) {
    extend(#{
        exposes: [e::enum_("motor_clb_position", access::SET, ["open", "close", "other", "clear"]).with_description("Motor Calibration By Position"),
            e::text("motor_clb_position_result", access::STATE).with_description("Motor Calibration Result")],
        from_zigbee: [#{ cluster: cluster, types: ["raw"], convert: |msg, meta| fz_calibration(msg.data.raw, meta.model) }],
        to_zigbee: [#{ key: ["motor_clb_position"],
            convert_set: |key, value, meta| #{ actions: tz_calibration(cluster, command, value, meta.device.model_id), state: #{ motor_clb_position: value } } }],
    })
}

fn fz_calibration(raw, model) {
    let p = |i| byte_at(raw, i);
    if model in dooya_models() {
        // the Raex protocol reports the calibration only in `motor_info`
        if p.call(0) == 1 && p.call(1) == 9 {
            let name = key_of([["open", 1], ["close", 2], ["other", 3], ["clear", 0x10]], p.call(2));
            let result = #{};
            if name != () { result[name] = "calibrated"; }
            return #{ motor_clb_position_result: result };
        }
        if p.call(0) == 1 && p.call(1) == 0x0b && p.call(2) == 0x10 {
            return #{ motor_clb_position_result: uncalibrated() };
        }
    } else if model in ak_models() {
        if p.call(0) == 1 && p.call(2) == 0x68 && p.call(3) == 4 {
            if p.call(6) == 2 { return #{ motor_clb_position_result: uncalibrated() }; }
            let name = key_of([["open", 0], ["close", 1], ["clear", 2]], p.call(6));
            let result = #{};
            if name != () { result[name] = "calibrated"; }
            return #{ motor_clb_position_result: result };
        }
    }
    ()
}

fn tz_calibration(cluster, command, value, model_id) {
    if model_id in dooya_models() {
        let mapping = [["open", 1], ["close", 2], ["other", 3], ["clear", 0x10]];
        let data = if value == "clear" { [1, 0x0b, mapped(mapping, value)] }
            else if value in ["open", "close", "other"] { [1, 9, mapped(mapping, value)] }
            else { [] };
        [send(cluster, command, data)]
    } else if model_id in raex_models() {
        let mapping = [["open", 1], ["close", 2], ["clear", 1]];
        let data = if value == "clear" { [0x22, 2, 0x76, mapped(mapping, value)] }
            else if value in ["open", "close", "other"] { [0x22, 2, 0x71, mapped(mapping, value)] }
            else { [] };
        [send(cluster, command, data)]
    } else if model_id in ak_models() {
        // setting and clearing a limit are the same command
        [send(cluster, command, [0, 0, 0x68, 4, 0, 1, mapped([["open", 0], ["close", 1], ["clear", 2]], value)])]
    } else {
        []
    }
}

// privateMotorMode
fn mode(cluster, command) {
    extend(#{
        exposes: [e::enum_("motor_mode", access::STATE_SET, ["inching", "continuou"]).with_description("Motor Mode")],
        from_zigbee: [#{ cluster: cluster, types: ["raw"], convert: |msg, meta| fz_mode(msg.data.raw, meta.model) }],
        to_zigbee: [#{ key: ["motor_mode"],
            convert_set: |key, value, meta| #{ actions: tz_mode(cluster, command, value, meta.device.model_id), state: #{ motor_mode: value } } }],
    })
}

fn fz_mode(raw, model) {
    let p = |i| byte_at(raw, i);
    // an unknown mode is herdsman's `{motor_mode: undefined}`, which publishes nothing new
    if model in dooya_models() {
        if p.call(0) == 1 && p.call(1) == 0x10 {
            let mode = key_of([["continuou", 0x20], ["inching", 0x30]], p.call(2));
            return if mode == () { #{} } else { #{ motor_mode: mode } };
        }
    } else if model in ak_models() {
        if p.call(0) == 1 && p.call(2) == 0x67 && p.call(3) == 4 {
            let mode = key_of([["continuou", 0], ["inching", 1]], p.call(6));
            return if mode == () { #{} } else { #{ motor_mode: mode } };
        }
    }
    ()
}

fn tz_mode(cluster, command, value, model_id) {
    if model_id in dooya_models() {
        [send(cluster, command, [1, 0x10, mapped([["continuou", 0x20], ["inching", 0x30]], value)])]
    } else if model_id in raex_models() {
        [send(cluster, command, [0x11, 2, 0x54, mapped([["continuou", 1], ["inching", 2]], value)])]
    } else if model_id in ak_models() {
        [send(cluster, command, [0, 0, 0x67, 4, 0, 1, mapped([["continuou", 0], ["inching", 1]], value)])]
    } else {
        []
    }
}

// privateReportMotorInfo
fn info(cluster) {
    extend(#{
        exposes: [e::text("motor_info", access::STATE).with_description("Motor Updated Info")],
        from_zigbee: [#{ cluster: cluster, types: ["raw"], convert: |msg, meta| fz_info(msg.data.raw, meta.model) }],
    })
}

// The fields of `motor_info` that aren't `undefined`
fn info_of(fields) {
    let info = #{};
    for pair in fields {
        if pair[1] != () { info[pair[0]] = pair[1]; }
    }
    #{ motor_info: info }
}

fn fz_info(raw, model) {
    let p = |i| byte_at(raw, i);
    if model in dooya_info_models() {
        if p.call(0) != 3 || p.call(1) != 1 { return (); }
        return info_of([
            ["motor_status", key_of([["open", 1], ["close", 2], ["stop", 3]], p.call(2))],
            ["motor_percentage", p.call(3)],
            ["motor_angle", p.call(4)],
            ["motor_itinerary", key_of([["none", 0], ["all", 1], ["hasOpen", 2], ["hasClose", 3], ["hasThird", 4]], p.call(5))],
            ["motor_speed", p.call(6)],
            ["motor_direction", key_of([["forward", 1], ["reverse", 2]], p.call(7))],
            ["motor_mode", key_of([["continuou", 1], ["inching", 2]], p.call(8))],
            ["battery", p.call(9)],
        ]);
    }
    if model in raex_models() {
        if p.call(0) != 0xa1 || p.call(1) != 0x0c { return (); }
        // herdsman reads bits of `payload[n].toString(2)`, which throws for a missing byte
        let status = p.call(2);
        let flags = p.call(8);
        if status == () || flags == () { throw "Cannot read properties of undefined (reading 'toString')"; }
        return info_of([
            // the low two bits: "01" open, "10" close, "00" stop
            ["motor_status", key_of([["open", 1], ["close", 2], ["stop", 0]], status & 3)],
            // 255: the motor doesn't know the percentage (angle)
            ["motor_percentage", p.call(3)],
            ["motor_angle", p.call(4)],
            ["motor_itinerary", key_of([["none", 0], ["hasOpen", 1], ["hasClose", 2], ["all", 3]], p.call(11))],
            ["motor_speed", p.call(9)],
            ["motor_direction", if (flags & 2) > 0 { "reverse" } else { "forward" }],
            ["motor_mode", if (flags & 4) > 0 { "inching" } else { "continuou" }],
            ["battery", p.call(5)],
        ]);
    }
    ()
}

// privateMotorSpeed
fn speed(cluster, command, min_speed, max_speed) {
    extend(#{
        exposes: [e::numeric("motor_speed", access::STATE_SET).with_description("Set the motor speed").with_value_min(min_speed).with_value_max(max_speed),
            e::numeric("supported_max_motor_speed", access::STATE).with_description("Supported max motor speed")],
        from_zigbee: [#{ cluster: cluster, types: ["raw"], convert: |msg, meta| fz_speed(msg.data.raw, meta.model) }],
        to_zigbee: [#{ key: ["motor_speed"],
            convert_set: |key, value, meta| {
                let model_id = meta.device.model_id;
                let actions = if model_id in dooya_info_models() { [send(cluster, command, [1, 0xd1, value])] }
                    else if model_id in raex_models() { [send(cluster, command, [0x11, 2, 0x53, value])] }
                    else { [] };
                #{ actions: actions, state: #{ motor_speed: value } }
            } }],
    })
}

fn fz_speed(raw, model) {
    if !(model in dooya_info_models()) { return (); }
    let p = |i| byte_at(raw, i);
    // 255: the motor has no speed adjustment
    if p.call(0) == 1 && p.call(1) == 0xd1 { return #{ motor_speed: p.call(2) }; }
    if p.call(0) == 2 && p.call(1) == 0x0e { return #{ supported_max_motor_speed: p.call(2) ?? 0 }; }
    ()
}

// The custom cluster the motors' protocol is carried in
fn cluster() {
    custom_cluster("customClusterEwelink", 0xef00, #{}, #{ commands: #{ "protocolData": #{ id: 0, parameters: [#{ "name": "data", "type": 1001 }] } } })
}

// The window covering configure of the curtains: lift position reporting
fn configure_lift() {
    zcl::setup_reporting(#{ cluster: "closuresWindowCovering", attribute: "currentPositionLiftPercentage",
        config: #{ min: 0, max: 3600, change: 10 }, access: "GET" })
}
