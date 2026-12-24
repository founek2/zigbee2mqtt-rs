// Ubisys: what several definitions share (src/lib/ubisys.ts, and the `ubisys` converters and
// `manufacturerOptions` of src/devices/ubisys.ts).

// Zcl.ManufacturerCode.UBISYS_TECHNOLOGIES_GMBH
fn code() { 0x10f2 }

// manufacturerOptions.ubisys
fn ubisys() { #{ manufacturer_code: 0x10f2 } }

// manufacturerOptions.ubisysNull: Ubisys doesn't accept a manufacturer code on some commands
// (https://github.com/Koenkk/zigbee-herdsman/issues/52)
fn ubisys_null() { #{ manufacturer_code: () } }

// The device management endpoint, which has the device setup cluster
fn setup_options() { #{ endpoint: 232, manufacturer_code: () } }

// ubisysModernExtend.addCustomClusterManuSpecificUbisysDeviceSetup(); it doesn't use a
// manufacturer code (https://github.com/Koenkk/zigbee-herdsman-converters/pull/4412). The
// output attributes are the LD6's only.
fn device_setup_cluster() {
    custom_cluster("manuSpecificUbisysDeviceSetup", 0xfc00, #{
        inputConfigurations: #{ id: 0x0000, type: 0x48, write: true },
        inputActions: #{ id: 0x0001, type: 0x48, write: true },
        outputConfigurations: #{ id: 0x0010, type: 0x48, write: true },
        outputEndpoints: #{ id: 0x0011, type: 0x19 },
    })
}

// ubisysModernExtend.addCustomClusterManuSpecificUbisysDimmerSetup()
fn dimmer_setup_cluster() {
    custom_cluster("manuSpecificUbisysDimmerSetup", 0xfc01, #{
        capabilities: #{ id: 0x0000, type: 0x18, write: true },
        status: #{ id: 0x0001, type: 0x18, write: true },
        mode: #{ id: 0x0002, type: 0x18, write: true },
    }, #{ manufacturer_code: 0x10f2 })
}

// ubisysModernExtend.addCustomClusterGenLevelCtrl(): the D1's minimum on level, the H10's valve
// settings
fn level_ctrl_cluster() {
    let a = |id, type_, max| #{ id: id, type: type_, manufacturer_code: 0x10f2, write: true, max: max };
    custom_cluster("genLevelCtrl", 0x0008, #{
        ubisysMinimumOnLevel: a.call(0x0000, 0x20, 0xff),
        ubisysValveType: #{ id: 0x0001, type: 0x18, manufacturer_code: 0x10f2, write: true },
        ubisysCyclePeriod: a.call(0x0002, 0x20, 0xff),
        ubisysSeason: a.call(0x0003, 0x30, 0xff),
        ubisysBackupLevel: a.call(0x0004, 0x20, 0xff),
        ubisysAlternateBackupLevel: a.call(0x0005, 0x20, 0xff),
        ubisysLowerRange: a.call(0x0006, 0x20, 0xff),
        ubisysUpperRange: a.call(0x0007, 0x20, 0xff),
        ubisysPumpThresholdOn: a.call(0x0008, 0x20, 0xff),
        ubisysPumpThresholdOff: a.call(0x0009, 0x20, 0xff),
        ubisysHeatingDemandEnableThreshold: a.call(0x000a, 0x20, 0xff),
        ubisysHeatingDemandDisableThreshold: a.call(0x000b, 0x20, 0xff),
        ubisysCoolingDemandEnableThreshold: a.call(0x000c, 0x20, 0xff),
        ubisysCoolingDemandDisableThreshold: a.call(0x000d, 0x20, 0xff),
    })
}

// ubisysModernExtend.addCustomClusterHvacThermostat(): the H10's (0x00..0x07) and the H1's
// (0x10..) attributes
fn thermostat_cluster() {
    let a = |id, type_| #{ id: id, type: type_, manufacturer_code: 0x10f2, write: true };
    let min = |id, type_, min| #{ id: id, type: type_, manufacturer_code: 0x10f2, write: true, min: min };
    let max = |id, type_, max| #{ id: id, type: type_, manufacturer_code: 0x10f2, write: true, max: max };
    custom_cluster("hvacThermostat", 0x0201, #{
        ubisysClassBTemperatureOffset: min.call(0x0000, 0x28, -128),
        ubisysReturnFlowTemperatureWeight: min.call(0x0001, 0x28, -128),
        ubisysRawOutdoorTemperature: a.call(0x0002, 0x4c),
        ubisysRawLocalTemperatureA: a.call(0x0003, 0x4c),
        ubisysRawLocalTemperatureB: a.call(0x0004, 0x4c),
        ubisysRawForwardFlowTemperature: a.call(0x0005, 0x4c),
        ubisysRawReturnFlowTemperature: a.call(0x0006, 0x4c),
        ubisysInstalledExtensions: a.call(0x0007, 0x1f),
        ubisysTemperatureOffset: min.call(0x0010, 0x28, -128),
        ubisysDefaultOccupiedHeatingSetpoint: min.call(0x0011, 0x29, -32768),
        ubisysVacationMode: a.call(0x0012, 0x10),
        ubisysRemoteTemperature: min.call(0x0013, 0x29, -32768),
        ubisysRemoteTemperatureValidDuration: max.call(0x0014, 0x21, 0x15180),
        ubisysDetectOpenWindow: a.call(0x0015, 0x18),
        ubisysOpenWindowState: a.call(0x0016, 0x18),
        ubisysOpenWindowSensitivity: max.call(0x0017, 0x21, 0xffff),
        ubisysOpenWindowDetectionPeriod: max.call(0x0018, 0x21, 0xffff),
        ubisysOpenWindowTimeout: max.call(0x0019, 0x21, 0xffff),
        ubisysProportionalGain: min.call(0x0020, 0x29, -32768),
        ubisysProportionalShift: min.call(0x0021, 0x28, -128),
        ubisysIntegralFactor: min.call(0x0022, 0x29, -32768),
    })
}

// ubisysModernExtend.pollCurrentSummDelivered(endpointId): the energy read every minute
// (`measurement_poll_interval`), from the endpoint given or, without one, the S1-R's: endpoint 4
// before hardware version 16 (series 1), else 1
fn poll_current_summ_delivered(endpoint) {
    let read = if endpoint == () {
        zcl::computed(|meta| [zcl::read("seMetering", ["currentSummDelivered"], #{ endpoint: metering_endpoint(meta.device) })])
    } else {
        zcl::read("seMetering", ["currentSummDelivered"], #{ endpoint: endpoint })
    };
    extend(#{
        options: [e::measurement_poll_interval()],
        poll: #{ interval: 60, option: "measurement_poll_interval", actions: [read] },
    })
}

// `device.hardwareVersion < 16 ? 4 : 1`
fn metering_endpoint(device) {
    let hw = device.hw_version;
    if is_number(hw) && hw < 16 { 4 } else { 1 }
}

// reporting.bind(ep, coordinator, ["seMetering"]), readMeteringMultiplierDivisor and
// instantaneousDemand on the metering endpoint
fn configure_metering(endpoint) {
    let on = #{ endpoint: endpoint };
    [
        zcl::bind("seMetering", on),
        zcl::read("seMetering", ["multiplier", "divisor"], on),
        zcl::report("seMetering", "instantaneousDemand", 5, 3600, 1, on),
    ]
}

// The factory default binding of an input endpoint to the endpoint it controls, recorded at
// the interview (`ep.addBinding(cluster, ep1)`): [[input endpoint, cluster, output endpoint]]
fn default_bindings(bindings) {
    [#{ events: ["deviceInterview"],
        actions: |event, meta| {
            let actions = [];
            for b in bindings {
                actions.push(zcl::record_binding(b[1], #{ endpoint: b[0], target: meta.device.ieee_address, target_endpoint: b[2] }));
            }
            actions
        } }]
}

// ubisys.fz.configure_device_setup
fn fz_configure_device_setup() {
    #{ cluster: "manuSpecificUbisysDeviceSetup", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let result = meta.state.configure_device_setup;
           if result == () { result = #{}; }
           if msg.data.inputConfigurations != () {
               result.input_configurations = msg.data.inputConfigurations;
           }
           if msg.data.inputActions != () {
               let actions = [];
               for a in msg.data.inputActions { actions.push(bytes_of(a)); }
               result.input_actions = actions;
           }
           #{ configure_device_setup: result }
       } }
}

// `Object.values(buffer)`
fn bytes_of(v) {
    if type_of(v) == "blob" {
        let out = [];
        for b in v { out.push(b); }
        out
    } else {
        v
    }
}

// ubisys.tz.configure_device_setup
fn tz_configure_device_setup() {
    #{ key: ["configure_device_setup"],
       convert_set: |key, value, meta| configure_device_setup(value, meta),
       // One attribute per request: with a longer InputActions table both together exceed a
       // single frame, which the device rejects with INSUFFICIENT_SPACE.
       convert_get: |key, meta| [
           zcl::read("manuSpecificUbisysDeviceSetup", [0x0000], setup_options()),
           zcl::read("manuSpecificUbisysDeviceSetup", [0x0001], setup_options()),
       ] }
}

fn configure_device_setup(value, meta) {
    // ubisys switched to writeStructured a while ago, the change log only goes back to 1.9.x
    // and it happened before that, but to be safe only use it on 1.9.0 and up. The LD6 numbers
    // its firmware separately (1.7.x) and supports it.
    let sw = meta.device.sw_build_id;
    if meta.device.model_id != "LD6"
        && (type_of(sw) != "string" || sw == "" || !semver_valid(sw, true) || semver_compare(sw, "1.9.0", true) < 0) {
        log_warning(`ubisys: update firmware of '${meta.options.friendly_name}' before writing configure_device_setup!`);
        return [];
    }
    let actions = [];
    if value.input_configurations != () {
        // example: [0, 0, 0, 0]
        actions.push(write_array("inputConfigurations", 0x08, value.input_configurations));
    }
    if value.input_actions != () {
        // example (default for C4): [[0,13,1,6,0,2], [1,13,2,6,0,2], [2,13,3,6,0,2], [3,13,4,6,0,2]]
        actions.push(write_array("inputActions", 0x41, value.input_actions));
    }
    if value.input_action_templates != () {
        actions += write_templates(value.input_action_templates, meta);
    }
    actions
}

// The whole array attribute in one record
fn write_array(attribute, element_type, elements) {
    zcl::write_structured("manuSpecificUbisysDeviceSetup", [
        #{ attribute: attribute, selector: #{}, type: 0x48, value: #{ elementType: element_type, elements: elements } },
    ], setup_options())
}

// Maximum payload of a single structured write. The adapter reports the limit it can send, but
// it is not exposed to converters, and the usable APS payload shrinks further with source
// routing. Use the largest payload the previous per-template chunking already produced
// (`dimmer_single`, four records) so that no request is larger than one that already worked.
fn max_structured_write_bytes() { 56 }

// input_action_templates: the input actions of each template, written as the entries 1.. of
// InputActions after their count at index 0
fn write_templates(value, meta) {
    if meta.is_group {
        // first client endpoint - depends on actual device
        throw "Not supported for groups";
    }
    // first input
    let input = 0;
    let endpoint = #{ S1: 2, S2: 3, D1: 2, J1: 2, C4: 1, LD6: 2 }[meta.model];
    // default group id
    let group_id = 0;
    let templates = if type_of(value) == "array" { value } else { [value] };
    let input_actions = [];
    for template in templates {
        let kind = template["type"];
        if !(kind in template_types()) {
            throw `input_action_templates: Template type '${js_text(kind)}' is not valid (valid types: ${join(template_types(), ",")})`;
        }
        if template.input != () { input = template.input; }
        if template.endpoint != () { endpoint = template.endpoint; }
        // C4 cover endpoints only start at 5
        if kind in ["cover", "cover_switch", "cover_up", "cover_down"] && meta.model == "C4" && is_number(endpoint) && endpoint < 5 {
            endpoint += 4;
        }
        if kind in ["dimmer_double", "cover", "cover_switch"] {
            // double inputs
            let inputs = if template.inputs != () { template.inputs } else { [input, input + 1] };
            input_actions += double_input_actions(kind, inputs, endpoint, template);
            if type_of(inputs) == "array" { input = max_of(inputs); }
        } else if kind in ["scene", "scene_switch"] {
            // scene(s) (always single input)
            if template.scene_id == () {
                throw `input_action_templates: Need an attribute 'scene_id' for '${kind}'`;
            }
            if template.group_id != () { group_id = template.group_id; }
            input_actions += scene_actions(kind, false, input, endpoint, group_id, template.scene_id);
            if template.scene_id_2 != () {
                if template.group_id_2 != () { group_id = template.group_id_2; }
                input_actions += scene_actions(kind, true, input, endpoint, group_id, template.scene_id_2);
            }
        } else {
            // single input, no scene(s)
            input_actions += single_input_actions(kind, input, endpoint, template);
        }
        log_warning(`ubisys: Using input ${js_text(input)} and endpoint ${js_text(endpoint)} for '${kind}'.`);
        input = js_inc(input);
        endpoint = js_inc(endpoint);
    }
    // XXX: input_action_templates is not validated, it could write values that don't fit an
    // OCTET_STR (e.g. a value > 0xff)
    let records = [];
    let index = 1;
    for a in input_actions {
        let bytes = [];
        for v in a { bytes.push(byte(v)); }
        records.push(#{ attribute: "inputActions", selector: #{ indexes: [index] }, type: 0x41, value: bytes });
        index += 1;
    }
    // the length of the octet string array at index 0
    let actions = [zcl::write_structured("manuSpecificUbisysDeviceSetup", [
        #{ attribute: "inputActions", selector: #{ indexes: [0] }, type: 0x21, value: records.len() },
    ], setup_options())];
    // In chunks, against frame overflow: one `dimmer_double` produces six records of 82 bytes
    // in all, which exceeds the APS payload limit once the ZCL header is added.
    let chunk = [];
    let chunk_bytes = 0;
    for r in records {
        // attrId (2) + selector indicator (1) + one index (2) + data type (1) + octet string length (1)
        let record_bytes = 7 + r.value.len();
        if chunk_bytes + record_bytes > max_structured_write_bytes() && !chunk.is_empty() {
            actions.push(zcl::write_structured("manuSpecificUbisysDeviceSetup", chunk, setup_options()));
            chunk = [];
            chunk_bytes = 0;
        }
        chunk.push(r);
        chunk_bytes += record_bytes;
    }
    if !chunk.is_empty() {
        actions.push(zcl::write_structured("manuSpecificUbisysDeviceSetup", chunk, setup_options()));
    }
    actions
}

// Object.keys(templateTypes), in herdsman's order
fn template_types() {
    ["toggle", "toggle_switch", "on_off_switch", "on", "off", "dimmer_single", "dimmer_double", "cover",
     "cover_switch", "cover_up", "cover_down", "scene", "scene_switch"]
}

// source: "Zigbee Device Physical Input Configurations Integrator’s Guide" (can be obtained
// directly from ubisys upon request)
fn single_input_actions(kind, input, endpoint, template) {
    switch kind {
        "toggle" => [[input, 0x0d, endpoint, 0x06, 0x00, 0x02]],
        "toggle_switch" => [[input, 0x0d, endpoint, 0x06, 0x00, 0x02], [input, 0x03, endpoint, 0x06, 0x00, 0x02]],
        "on_off_switch" => [[input, 0x0d, endpoint, 0x06, 0x00, 0x01], [input, 0x03, endpoint, 0x06, 0x00, 0x00]],
        "on" => [[input, 0x0d, endpoint, 0x06, 0x00, 0x01]],
        "off" => [[input, 0x0d, endpoint, 0x06, 0x00, 0x00]],
        "dimmer_single" => {
            let up = if js_truthy(template.no_onoff) || js_truthy(template.no_onoff_up) { 0x01 } else { 0x05 };
            let down = if js_truthy(template.no_onoff) || js_truthy(template.no_onoff_down) { 0x01 } else { 0x05 };
            let rate = if js_truthy(template.rate) { template.rate } else { 50 };
            [
                [input, 0x07, endpoint, 0x06, 0x00, 0x02],
                [input, 0x86, endpoint, 0x08, 0x00, up, 0x00, rate],
                [input, 0xc6, endpoint, 0x08, 0x00, down, 0x01, rate],
                [input, 0x0b, endpoint, 0x08, 0x00, 0x03],
            ]
        }
        "cover_up" => [[input, 0x0d, endpoint, 0x02, 0x01, 0x00]],
        "cover_down" => [[input, 0x0d, endpoint, 0x02, 0x01, 0x01]],
    }
}

fn double_input_actions(kind, inputs, endpoint, template) {
    let first = if type_of(inputs) == "array" && inputs.len() > 0 { inputs[0] } else { () };
    let second = if type_of(inputs) == "array" && inputs.len() > 1 { inputs[1] } else { () };
    switch kind {
        "dimmer_double" => {
            let up = if js_truthy(template.no_onoff) || js_truthy(template.no_onoff_up) { 0x01 } else { 0x05 };
            let down = if js_truthy(template.no_onoff) || js_truthy(template.no_onoff_down) { 0x01 } else { 0x05 };
            let rate = if js_truthy(template.rate) { template.rate } else { 50 };
            [
                [first, 0x07, endpoint, 0x06, 0x00, 0x01],
                [first, 0x06, endpoint, 0x08, 0x00, up, 0x00, rate],
                [first, 0x0b, endpoint, 0x08, 0x00, 0x03],
                [second, 0x07, endpoint, 0x06, 0x00, 0x00],
                [second, 0x06, endpoint, 0x08, 0x00, down, 0x01, rate],
                [second, 0x0b, endpoint, 0x08, 0x00, 0x03],
            ]
        }
        "cover" => [
            [first, 0x0d, endpoint, 0x02, 0x01, 0x00],
            [first, 0x07, endpoint, 0x02, 0x01, 0x02],
            [second, 0x0d, endpoint, 0x02, 0x01, 0x01],
            [second, 0x07, endpoint, 0x02, 0x01, 0x02],
        ],
        "cover_switch" => [
            [first, 0x0d, endpoint, 0x02, 0x01, 0x00],
            [first, 0x03, endpoint, 0x02, 0x01, 0x02],
            [second, 0x0d, endpoint, 0x02, 0x01, 0x01],
            [second, 0x03, endpoint, 0x02, 0x01, 0x02],
        ],
    }
}

// scene and scene_switch; `second` for scene_id_2 (getInputActions2)
fn scene_actions(kind, second, input, endpoint, group_id, scene_id) {
    let command = if kind == "scene" {
        if second { 0x06 } else { 0x07 }
    } else {
        if second { 0x03 } else { 0x0d }
    };
    let group = js_int(group_id);
    [[input, command, endpoint, 0x05, 0x00, 0x05, group & 0xff, group >> 8, scene_id]]
}

// Math.max(...values)
fn max_of(values) {
    let max = ();
    for v in values {
        if max == () || js_number(v) > js_number(max) { max = v; }
    }
    if max == () { js_number("-Infinity") } else { max }
}

// `v + 1` of an input or endpoint, which may be undefined (no endpoint for the model): NaN
fn js_inc(v) {
    if is_number(v) && !(type_of(v) == "f64" && v.is_nan()) { v + 1 } else { js_number("NaN") }
}

// `${v}` of an input or endpoint
fn js_text(v) {
    if v == () { "undefined" } else { js_string(v) }
}

// A JavaScript bit operand (ToInt32 within the values used here): NaN and undefined are 0
fn js_int(v) {
    let n = js_number(v);
    if n.is_nan() || n.is_infinite() { 0 } else { n.to_int() }
}

// Buffer.from([..]) of one value: modulo 256, NaN and undefined 0
fn byte(v) {
    js_int(v) & 0xff
}

// ubisys.fz.dimmer_setup
fn fz_dimmer_setup() {
    #{ cluster: "manuSpecificUbisysDimmerSetup", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let bit = |v, mask| (v & mask) != 0;
           let c = msg.data.capabilities;
           if c != () {
               return #{
                   capabilities_forward_phase_control: bit.call(c, 1),
                   capabilities_reverse_phase_control: bit.call(c, 2),
                   capabilities_reactance_discriminator: bit.call(c, 0x20),
                   capabilities_configurable_curve: bit.call(c, 0x40),
                   capabilities_overload_detection: bit.call(c, 0x80),
               };
           }
           let s = msg.data.status;
           if s != () {
               return #{
                   status_forward_phase_control: bit.call(s, 1),
                   status_reverse_phase_control: bit.call(s, 2),
                   status_overload: bit.call(s, 8),
                   status_capacitive_load: bit.call(s, 0x40),
                   status_inductive_load: bit.call(s, 0x80),
               };
           }
           let mode = msg.data.mode;
           if mode != () {
               return #{ mode_phase_control: get_from_lookup(mode & 3, [[0, "automatic"], [1, "forward"], [2, "reverse"]]) };
           }
       } }
}

// ubisys.tz.dimmer_setup
fn tz_dimmer_setup() {
    #{ key: ["capabilities_forward_phase_control", "capabilities_reverse_phase_control",
             "capabilities_reactance_discriminator", "capabilities_configurable_curve",
             "capabilities_overload_detection", "status_forward_phase_control",
             "status_reverse_phase_control", "status_overload", "status_capacitive_load",
             "status_inductive_load", "mode_phase_control"],
       convert_set: |key, value, meta| {
           let actions = [];
           if key == "mode_phase_control" {
               assert_string(value, "mode_phase_control");
               let phase_control = value.to_lower();
               validate_value(phase_control, ["automatic", "forward", "reverse"]);
               let mode = get_from_lookup(phase_control, [["automatic", 0], ["forward", 1], ["reverse", 2]]);
               actions.push(zcl::write("manuSpecificUbisysDimmerSetup", [["mode", mode]], ubisys_null()));
           }
           actions + read_dimmer_setup()
       },
       convert_get: |key, meta| read_dimmer_setup() }
}

fn read_dimmer_setup() {
    [
        zcl::read("manuSpecificUbisysDimmerSetup", ["capabilities"], ubisys_null()),
        zcl::read("manuSpecificUbisysDimmerSetup", ["status"], ubisys_null()),
        zcl::read("manuSpecificUbisysDimmerSetup", ["mode"], ubisys_null()),
    ]
}

// ubisys.fz.dimmer_setup_genLevelCtrl
fn fz_minimum_on_level() {
    #{ cluster: "genLevelCtrl", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           if msg.data.ubisysMinimumOnLevel != () {
               #{ minimum_on_level: msg.data.ubisysMinimumOnLevel }
           }
       } }
}

// ubisys.tz.dimmer_setup_genLevelCtrl
fn tz_minimum_on_level() {
    #{ key: ["minimum_on_level"],
       convert_set: |key, value, meta| [
           zcl::write("genLevelCtrl", [["ubisysMinimumOnLevel", value]], ubisys()),
           zcl::read("genLevelCtrl", ["ubisysMinimumOnLevel"], ubisys()),
       ],
       convert_get: |key, meta| [zcl::read("genLevelCtrl", ["ubisysMinimumOnLevel"], ubisys())] }
}
