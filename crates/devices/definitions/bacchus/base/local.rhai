// Modern extends local to herdsman's src/devices/bacchus.ts (`timeHHMM`, `binaryWithOnOffCommand`,
// `energy`). Scripts use them with `import "local";` as `local::time_hhmm(#{..})`, ...

// time_to_str_min: seconds as the "HH:MM" of `new Date(null)` + seconds (UTC)
fn time_to_str_min(time) {
    let t = time % 86400;
    if t < 0 { t += 86400; }
    js_string(t / 3600).pad_start(2, "0") + ":" + js_string((t % 3600) / 60).pad_start(2, "0")
}

// str_min_to_time: Number("HH") * 3600 + Number("MM") * 60
fn str_min_to_time(text) {
    js_number(text.sub_string(0, 2)) * 60 * 60 + js_number(text.sub_string(3, 2)) * 60
}

// timeHHMM({name, cluster, attribute, access, description}): a genTime uint32 attribute (seconds)
// as "HH:MM" text; configure binds the cluster
fn time_hhmm(args) {
    let name = args.name;
    let cluster = args.cluster;
    let attribute = args.attribute;
    let access = args.access ?? "ALL";
    let access_bits = #{ STATE: access::STATE, STATE_GET: access::STATE_GET, STATE_SET: access::STATE_SET,
                         SET: access::SET, GET: access::GET, ALL: access::ALL }[access];
    let tz = #{ key: [name] };
    if (access_bits & access::SET) != 0 {
        tz.convert_set = |key, value, meta| {
            let state = #{};
            state[key] = value;
            let seconds = str_min_to_time(js_string(value)).to_int();
            #{ actions: [zcl::write(cluster, attribute, "uint32", seconds)], state: state }
        };
    }
    if (access_bits & access::GET) != 0 {
        tz.convert_get = |key, meta| [zcl::read(cluster, [attribute])];
    }
    [extend(#{
        exposes: [e::text(name, access_bits).with_description(args.description)],
        from_zigbee: [#{ cluster: "genTime", types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                let v = msg.data[attribute];
                if v == () { return (); }
                let result = #{};
                result[name] = time_to_str_min(v);
                result
            } }],
        to_zigbee: [tz],
    }), bind_cluster(#{ cluster: cluster, cluster_type: "input" })]
}

// binaryWithOnOffCommand(args): m.binary whose set sends the on / off / toggle command and reads
// the attribute back; configure only sets up reporting on `endpoint_name`
fn binary_with_on_off_command(args) {
    let name = args.name;
    let cluster = args.cluster;
    let attribute = args.attribute;
    let access = args.access ?? "ALL";
    let ext = without_configure(without_to_zigbee(binary(args)));
    let tz = #{ key: [name] };
    if access == "ALL" || access == "SET" || access == "STATE_SET" {
        tz.convert_set = |key, value, meta| {
            let state = if type_of(value) == "string" { value.to_lower() } else { () };
            if !["toggle", "off", "on"].contains(state) {
                throw `'${if state == () { "null" } else { state }}' not allowed, choose between: toggle,off,on`;
            }
            let result = #{};
            result[key] = value;
            #{ actions: [zcl::command(cluster, state, #{}), zcl::read(cluster, [attribute])], state: result }
        };
    }
    if access == "ALL" || access == "GET" || access == "STATE_GET" {
        tz.convert_get = |key, meta| [zcl::read(cluster, [attribute])];
    }
    // herdsman keeps the converter without convertSet / convertGet for STATE: a set or get of
    // the key then fails with "No converter available for 'set' '<key>'"
    let result = [ext, extend(#{ to_zigbee: [tz] })];
    if args.reporting != () {
        result.push(extend(#{ configure: [zcl::setup_reporting(#{ cluster: cluster, attribute: attribute,
            config: args.reporting, access: access, endpoint_names: [args.endpoint_name] })] }));
    }
    result
}

// energy(args): m.numeric of a seMetering attribute read as a signed 32 bit value
// (`value & 0xffffffff`), divided by `scale` and rounded to `precision`; configure binds the
// cluster and sets up reporting
fn energy(args) {
    let name = args.name;
    let attribute = args.attribute;
    let scale = args.scale;
    let precision = args.precision;
    let cluster = args.cluster;
    let access = args.access ?? "ALL";
    let exposes = without_configure(without_to_zigbee(without_from_zigbee(numeric(args))));
    let tz = #{ key: [name] };
    if access == "ALL" || access == "GET" || access == "STATE_GET" {
        tz.convert_get = |key, meta| [zcl::read(cluster, [attribute])];
    }
    let result = [exposes, extend(#{
        from_zigbee: [#{ cluster: "seMetering", types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                let v = msg.data[attribute];
                if v == () { return (); }
                let n = v.to_int() & 0xffffffff;
                if n >= 0x80000000 { n -= 0x100000000; }
                let value = if scale != () { n / scale.to_float() } else { n };
                if precision != () { value = precision_round(value, precision); }
                let out = #{};
                out[name] = value;
                out
            } }],
        to_zigbee: [tz],
    }), bind_cluster(#{ cluster: cluster, cluster_type: "input" })];
    if args.reporting != () {
        result.push(extend(#{ configure: [zcl::setup_reporting(#{ cluster: cluster, attribute: attribute,
            config: args.reporting, access: access })] }));
    }
    result
}
