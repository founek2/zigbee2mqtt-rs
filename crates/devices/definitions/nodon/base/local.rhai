// lib/nodon.ts switchTypeOnOff / switchTypeWindowCovering: the wired switch type (manufacturer
// specific attribute 0x1001 of genOnOff / closuresWindowCovering), exposed only on firmware
// newer than 3.4.0 (strict semver) and not on the dummy device
fn switch_type(name, cluster, endpoint_name) {
    let args = #{ name: name, lookup: [["bistable", 0], ["monostable", 1], ["auto_detect", 2]], cluster: cluster,
        attribute: #{ id: 0x1001, type: 48 }, description: "Select the switch type wire to the device.", manufacturer_code: 4747 };
    if endpoint_name != () { args.endpoint_name = endpoint_name; }
    when_sw_build(enum_lookup(args), "gt", "3.4.0", #{})
}
fn switch_type_on_off() { switch_type("switch_type_on_off", "genOnOff", ()) }
fn switch_type_on_off(endpoint_name) { switch_type("switch_type_on_off", "genOnOff", endpoint_name) }
fn switch_type_window_covering() { switch_type("switch_type_window_covering", "closuresWindowCovering", ()) }

// lib/nodon.ts impulseMode: the impulse duration (genOnOff attribute 0x0001, manufacturer NodOn),
// exposed like switch_type only on firmware newer than 3.4.0
fn impulse_mode() {
    let args = #{ name: "impulse_mode_configuration", unit: "ms", cluster: "genOnOff",
        attribute: #{ id: 0x0001, type: 0x21 }, value_min: 0, value_max: 10000, scale: 1,
        description: "Set the impulse duration in milliseconds (set value to 0 to deactivate the impulse mode).",
        manufacturer_code: 4747 };
    when_sw_build(numeric(args), "gt", "3.4.0", #{})
}

// lib/nodon.ts wiredInputBind: the wired input drives the device through a bind of the endpoint
// to itself. The option `wired_input_enabled[_<suffix>]` binds or unbinds it when it changes and
// keeps the choice in device.meta, which a later configure respects.
fn wired_input_bind(cluster, endpoint_id, option_suffix) {
    let option_name = if option_suffix == () { "wired_input_enabled" } else { `wired_input_enabled_${option_suffix}` };
    let meta_key = if option_suffix == () {
        "wiredInputEnabled"
    } else {
        let upper = option_suffix;
        upper.make_upper();
        `wiredInputEnabled${upper}`
    };
    extend(#{
        options: [
            e::binary(option_name, access::SET, true, false)
                .with_description("Whether the wired input physically drives the device via a Zigbee self-bind (default " +
                    "true). Set to false to permanently disable this — unlike removing the bind from the " +
                    "Bind tab, this choice persists across any future reconfigure."),
        ],
        on_event: [#{ events: ["deviceOptionsChanged"], actions: |event, meta| {
            let from = meta.event_data.from[option_name];
            let to = meta.event_data.to[option_name];
            if from == to && type_of(from) == type_of(to) { return []; }
            let enabled = to != false;
            if meta.device.get_endpoint(endpoint_id) == () {
                throw `Cannot read properties of undefined (reading '${if enabled { "bind" } else { "unbind" }}')`;
            }
            let target = #{ endpoint: endpoint_id, target: meta.device.ieee_address, target_endpoint: endpoint_id };
            let bind = if enabled { zcl::bind(cluster, target) } else { zcl::unbind_if_bound(cluster, target) };
            [zcl::attempt([bind, zcl::set_device_meta(meta_key, enabled)], [zcl::rethrow()])]
        } }],
        configure: [
            zcl::computed(|meta| {
                if meta.device.meta[meta_key] == false { return []; }
                if meta.device.get_endpoint(endpoint_id) == () {
                    throw "Cannot read properties of undefined (reading 'bind')";
                }
                [zcl::bind(cluster, #{ endpoint: endpoint_id, target: meta.device.ieee_address, target_endpoint: endpoint_id })]
            }),
        ],
    })
}
fn wired_input_bind(cluster, endpoint_id) { wired_input_bind(cluster, endpoint_id, ()) }
