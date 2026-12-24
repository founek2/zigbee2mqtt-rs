// Modern extends local to herdsman's src/devices/yandex.ts: `enumLookupWithSetCommand` and
// `binaryWithSetCommand`, m.enumLookup / m.binary whose set sends a command of the custom
// cluster (one uint8 / boolean parameter) and reads the attribute back, and `reinterview()`. herdsman names the
// command (`setCommand`); here it is its ID (`set_command`, from YandexCluster /
// YandexThermostatCluster). Scripts use them with `import "local";`.

// The toZigbee of both: the command with the raw value, then a read of the attribute
fn set_command_tz(args, raw_value) {
    let name = args.name;
    let cluster = args.cluster;
    let attribute = args.attribute;
    let command = args.set_command;
    let opts = #{};
    if args.manufacturer_code != () { opts.manufacturer_code = args.manufacturer_code; }
    #{ key: [name],
       convert_set: |key, value, meta| {
           let state = #{};
           state[key] = value;
           #{ actions: [zcl::command(cluster, command, [raw_value.call(value)], opts),
                        zcl::read(cluster, [attribute], opts)],
              state: state }
       },
       convert_get: |key, meta| [zcl::read(cluster, [attribute], opts)] }
}

fn without_set_command(args) {
    let a = args;
    a.remove("set_command");
    a
}

// enumLookupWithSetCommand(args)
fn enum_lookup_with_set_command(args) {
    let lookup = args.lookup;
    [without_to_zigbee(enum_lookup(without_set_command(args))),
     extend(#{ to_zigbee: [set_command_tz(args, |value| get_from_lookup(value, lookup))] })]
}

// binaryWithSetCommand(args): `value === valueOn[0] ? valueOn[1] : valueOff[1]`
fn binary_with_set_command(args) {
    let on = args.value_on;
    let off = args.value_off;
    [without_to_zigbee(binary(without_set_command(args))),
     extend(#{ to_zigbee: [set_command_tz(args, |value| if value == on[0] { on[1] } else { off[1] })] })]
}

// `reinterview()`: on `deviceAnnounce` the device is interviewed again, every endpoint with a
// genOnOff output is bound, and the exposes are published again; a failure is logged. herdsman
// keeps the coordinator endpoint its configure got in a variable of the extend, for every
// device of the definition, and starts with the number 1: until a device of the definition is
// configured after a restart, `endpoint.bind("genOnOff", 1)` binds to group 1. Kept as it is.
fn reinterview(model) {
    let scope = "yandex_reinterview_" + model;
    extend(#{
        configure: [zcl::computed(|meta| {
            store_put(scope, "configured", true);
            []
        })],
        on_event: [#{ events: ["deviceAnnounce"], actions: |event, meta| {
            let ieee = meta.device.ieee_address;
            [zcl::attempt([
                zcl::interview(true),
                zcl::computed(|meta| {
                    log_info(`Successfully interviewed '${ieee}'`);
                    let to = if store_get(scope, "configured") == true { #{} } else { #{ target_group: 1 } };
                    meta.device.endpoints
                        .filter(|ep| 6 in ep.output_clusters)
                        .map(|ep| zcl::bind("genOnOff", to + #{ endpoint: ep.id }))
                }),
                zcl::exposes_changed(),
            ], [zcl::log_error(`Reinterview failed for '${ieee} with error 'Error: {error}'`)])]
        } }],
    })
}
