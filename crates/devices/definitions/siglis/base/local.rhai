// lib of src/devices/siglis.ts, shared by the zigfred switches. Configure reads which of the
// device's endpoints are enabled (`genBasic.deviceEnabled`) into the device's meta, and the
// exposes show those, or what the options `<part>_enabled` ("true" / "false") say.

// `siglisExtend.addManuSpecificSiglisZigfredCluster()`
fn cluster() {
    custom_cluster("manuSpecificSiglisZigfred", 64578, #{ "buttonEvent": #{ id: 8, type: 35, write: true, max: 4294967295 } }, #{ manufacturer_code: 4764, commands: #{ "siglisZigfredButtonEvent": #{ id: 2, parameters: [#{ "name": "button", "type": 32, "max": 255 }, #{ "name": "type", "type": 32, "max": 255 }, #{ "name": "duration", "type": 33, "max": 65535 }] } } })
}

// `zifgredFromZigbeeButtonEvent`
fn fz_button_event() {
    #{ cluster: "manuSpecificSiglisZigfred", types: ["commandSiglisZigfredButtonEvent"],
       convert: |msg, meta| {
           let button = get_from_lookup(msg.data.button, #{ "0": "button_1", "1": "button_2", "2": "button_3", "3": "button_4" });
           let type_ = get_from_lookup(msg.data.type, #{ "0": "release", "1": "single", "2": "double", "3": "hold" });
           if button != () && type_ != () { #{ action: `${button}_${type_}` } } else { () }
       } }
}

// `buttonEventExposes`
fn button_exposes() {
    let actions = [];
    for b in 1..=4 { for t in ["single", "double", "hold", "release"] { actions.push(`button_${b}_${t}`); } }
    e::action(actions)
}

fn option_enum(name, description) { e::enum_(name, access::SET, ["auto", "true", "false"]).with_description(description) }

// `checkOption(device, options, key)`: the option when it is "true" or "false", else what
// configure found (`checkMetaOption`)
fn check_option(device, options, key) {
    let value = if options != () { options[key] } else { () };
    if value == "true" { return true; }
    if value == "false" { return false; }
    if is_dummy_device(device) || device.meta == () { return false; }
    let enabled = device.meta[key];
    enabled != () && enabled != false && enabled != 0 && enabled != ""
}

// A light of brightness, or a switch when it can't dim (`<part>_dimming_enabled`)
fn dimmer_expose(device, options, part, endpoint) {
    if check_option(device, options, `${part}_dimming_enabled`) {
        e::light().with_brightness().with_endpoint(endpoint)
    } else {
        e::switch_().with_endpoint(endpoint)
    }
}

fn front_surface_expose() { e::light().with_brightness().with_color(["xy"]).with_endpoint("l1") }

// `setMetaOption(device, key, (await ep.read("genBasic", ["deviceEnabled"])).deviceEnabled === 1)`,
// then `then` when enabled
fn read_enabled(endpoint, key, then) {
    zcl::read_then(zcl::read("genBasic", ["deviceEnabled"], #{ endpoint: endpoint }), |values, meta| {
        let enabled = values.deviceEnabled == 1;
        [zcl::set_device_meta(key, enabled)] + if enabled { then } else { [] }
    })
}

// `reporting.bind(..)`, `reporting.onOff(..)` and, when it dims, `reporting.brightness(..)`
fn bind_light(endpoint, clusters, dims) {
    let options = #{ endpoint: endpoint };
    let steps = clusters.map(|c| zcl::bind(c, options));
    steps.push(zcl::report("genOnOff", "onOff", 0, 3600, 0, options));
    if dims { steps.push(zcl::report("genLevelCtrl", "currentLevel", 1, 3600, 1, options)); }
    steps
}

// The front surface LED on endpoint 5
fn configure_front_surface() {
    read_enabled(5, "front_surface_enabled", bind_light(5, ["genOnOff", "genLevelCtrl", "manuSpecificSiglisZigfred"], true))
}

// A cover with its position, and its tilt when `<part>_tilt_enabled`
fn cover_expose(device, options, part, endpoint) {
    let cover = e::cover().set_access("state", access::STATE_SET | access::STATE_GET).with_position();
    if check_option(device, options, `${part}_tilt_enabled`) { cover = cover.with_tilt(); }
    cover.with_endpoint(endpoint)
}

// A cover endpoint: bound and reported when enabled, its tilt when it is a tilt blind
// (`windowCoveringType` 8)
fn configure_cover(endpoint, part) {
    let options = #{ endpoint: endpoint };
    let tilt_key = `${part}_tilt_enabled`;
    zcl::read_then(zcl::read("genBasic", ["deviceEnabled"], options), |values, meta| {
        let enabled = values.deviceEnabled == 1;
        if !enabled { return [zcl::set_device_meta(`${part}_enabled`, false), zcl::set_device_meta(tilt_key, false)]; }
        [
            zcl::set_device_meta(`${part}_enabled`, true),
            zcl::bind("closuresWindowCovering", options),
            zcl::report("closuresWindowCovering", "currentPositionLiftPercentage", 1, 65000, 1, options),
            zcl::read_then(zcl::read("closuresWindowCovering", ["windowCoveringType"], options), |values, meta| {
                let tilt = values.windowCoveringType == 8;
                [zcl::set_device_meta(tilt_key, tilt)] + if tilt { [zcl::report("closuresWindowCovering", "currentPositionTiltPercentage", 1, 65000, 1, options)] } else { [] }
            }),
        ]
    })
}

// `coverAndLightToZigbee`: the covers' endpoints (11, 12) take the cover converters, the others
// the light's
fn tz_cover_and_light() {
    #{ key: ["state", "brightness", "brightness_percent", "on_time", "position", "tilt"],
       options: [e::transition()],
       convert_set: |key, value, meta| {
           if is_cover(meta) {
               if key == "state" { return tz::cover_state().convert_set(key, value, meta); }
               if key == "position" || key == "tilt" { return tz::cover_position_tilt().convert_set(key, value, meta); }
           } else if key in ["state", "brightness", "brightness_percent", "on_time"] {
               return tz::light_onoff_brightness().convert_set(key, value, meta);
           }
           ()
       },
       convert_get: |key, meta| {
           if key == "state" && is_cover(meta) { return tz::cover_position_tilt().convert_get("position", meta); }
           if key == "brightness" { return [zcl::read("genLevelCtrl", ["currentLevel"])]; }
           if key == "state" { return tz::on_off().convert_get(key, meta); }
           []
       } }
}

fn is_cover(meta) { meta.endpoint_name == "l6" || meta.endpoint_name == "l7" }
