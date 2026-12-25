// MiBoxer FUT089Z — RGB+CCT Remote
// Port of the zigbee-herdsman-converters definition (src/devices/miboxer.ts, "FUT089Z").

// MAX_ZONES, DEFAULT_GROUP_ID_BASE (functions don't see a script's constants)
fn max_zones() { 8 }
fn default_group_id_base() { 100 }

fn zone_option_keys() {
    let keys = [];
    for zone in 1..=max_zones() { keys.push(`zone_${zone}_group_id`); }
    keys
}

// getZoneGroupMapping(options): zone → group, 100 + zone unless an option gives another
fn zone_group_mapping(options) {
    let mapping = [];
    for zone in 1..=max_zones() {
        let value = options[`zone_${zone}_group_id`];
        let number = type_of(value) == "i64" || type_of(value) == "f64";
        mapping.push(if number && value > 0 { value } else { default_group_id_base() + zone });
    }
    mapping
}

// getZoneSuffixFromGroupId: () for a command not sent to a group
fn zone_suffix(group_id, options) {
    if group_id == () || group_id == 0 { return (); }
    let zone = zone_group_mapping(options).index_of(|g| g == group_id);
    if zone < 0 || options.zone_actions != true { return ""; }
    `_zone_${zone + 1}`
}

// createZoneAwareConverter(base) (with the base's cluster and types): its action with the zone of the group
fn zone_aware(base, cluster, types) {
    #{ cluster: cluster, types: types,
       convert: |msg, meta| {
           let suffix = zone_suffix(msg.group_id, meta.options);
           if suffix == () { return (); }
           let result = base.convert(msg, meta);
           if type_of(result) != "map" || !("action" in result) { return result; }
           result.action = `${result.action}${suffix}`;
           result
       } }
}

fn zone_actions(enabled) {
    let base = ["on", "off", "brightness_move_to_level", "color_temperature_move", "move_to_hue_and_saturation"];
    if !enabled { return base; }
    let actions = [];
    for zone in 1..=max_zones() {
        for action in base { actions.push(`${action}_zone_${zone}`); }
    }
    actions
}

fn zone_options() {
    let options = [];
    for zone in 1..=max_zones() {
        options.push(e::numeric(`zone_${zone}_group_id`, access::SET)
            .with_description(`Group ID for zone ${zone} (default: ${default_group_id_base() + zone})`)
            .with_value_min(1).with_value_max(65535));
    }
    options + [
        e::binary("expose_values", access::SET, true, false).with_description("Expose additional numeric values for action properties (hue, saturation, level, etc.)"),
        e::binary("zone_actions", access::SET, true, false).with_description("Publish zone-specific actions with zone IDs (e.g., on_zone_1, off_zone_2)"),
    ]
}

// genGroups miboxerSetZones with the zones' groups
fn set_zones(options) {
    let zones = [];
    for (group, i) in zone_group_mapping(options) { zones.push(#{ zoneNum: i + 1, groupId: group }); }
    zcl::command("genGroups", "miboxerSetZones", #{ zones: zones }, #{ endpoint: 1 })
}

device(#{
    fingerprint: [
        #{ model_id: "TS1002", manufacturer_name: "_TZ3000_xwh1e22x" },
        #{ model_id: "TS1002", manufacturer_name: "_TZ3000_zwszqdpy" },
    ],
    model: "FUT089Z",
    vendor: "MiBoxer",
    description: "RGB+CCT Remote",
    white_label: [
        #{ vendor: "Ledron", model: "YK-16", description: "RGB+CCT Remote", fingerprint: [#{ manufacturer_name: "_TZ3000_zwszqdpy" }] },
    ],

    extend: [
        custom_cluster("genGroups", 4, #{  }, #{ commands: #{ "miboxerSetZones": #{ id: 240, parameters: [#{ "name": "zones", "type": 1012 }] } } }),
        custom_cluster("genOnOff", 6, #{ "tuyaBacklightSwitch": #{ id: 20480, type: 48, write: true, max: 255 }, "tuyaBacklightMode": #{ id: 32769, type: 48, write: true, max: 255 }, "moesStartUpOnOff": #{ id: 32770, type: 48, write: true, max: 255 }, "tuyaOperationMode": #{ id: 32772, type: 48, write: true, max: 255 } }, #{ commands: #{ "tuyaCountdown": #{ id: 240, parameters: [#{ "name": "data", "type": 1008 }] }, "tuyaAction2": #{ id: 252, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "tuyaAction": #{ id: 253, parameters: [#{ "name": "value", "type": 32, "max": 255 }, #{ "name": "data", "type": 1008 }] } } }),
        // miboxerFut089zControls()
        extend(#{
            from_zigbee: [
                zone_aware(fz::command_on(), "genOnOff", ["commandOn"]),
                zone_aware(fz::command_off(), "genOnOff", ["commandOff"]),
                zone_aware(fz::command_move_to_level(), "genLevelCtrl", ["commandMoveToLevel", "commandMoveToLevelWithOnOff"]),
                zone_aware(fz::command_move_to_color_temp(), "lightingColorCtrl", ["commandMoveToColorTemp"]),
                zone_aware(fz::command_move_to_hue_and_saturation(), "lightingColorCtrl", ["commandMoveToHueAndSaturation"]),
                fz::battery(),
                tuya::fz_switch_scene(),
                // actionPropertyConverters: the action's values, with the `expose_values` option
                #{ cluster: "lightingColorCtrl", types: ["commandMoveToHueAndSaturation"],
                   convert: |msg, meta| if meta.options.expose_values == true { #{ hue: msg.data.hue, saturation: msg.data.saturation } } },
                #{ cluster: "lightingColorCtrl", types: ["commandMoveToColorTemp"],
                   convert: |msg, meta| if meta.options.expose_values == true { #{ color_temperature: msg.data.colortemp } } },
                #{ cluster: "genLevelCtrl", types: ["commandMoveToLevel", "commandMoveToLevelWithOnOff"],
                   convert: |msg, meta| if meta.options.expose_values == true { #{ level: msg.data.level } } },
            ],
            // herdsman's [e.battery(), e.battery_voltage(), (device, options) => [..]] as one function
            exposes: |device, options| {
                let list = [e::battery(), e::battery_voltage(), e::action(zone_actions(options.zone_actions == true))];
                if options.expose_values == true {
                    list += [
                        e::numeric("hue", access::STATE_GET).with_description("Hue value from last action").with_value_min(0).with_value_max(254),
                        e::numeric("saturation", access::STATE_GET).with_description("Saturation value from last action").with_value_min(0).with_value_max(254),
                        e::numeric("color_temperature", access::STATE_GET).with_description("Color temperature value from last action").with_unit("mired").with_value_min(153).with_value_max(500),
                        e::numeric("level", access::STATE_GET).with_description("Level value from last action").with_value_min(0).with_value_max(254),
                    ];
                }
                list
            },
            options: zone_options(),
            on_event: [
                // the zones sent again when a zone's group changes; an error is logged
                #{ events: ["deviceOptionsChanged"], options: zone_option_keys(),
                   actions: |event, meta| [zcl::attempt([set_zones(meta.options)],
                       [zcl::log_error("Failed to update zone configuration: {error}")])] },
                // after any change of the options
                #{ events: ["deviceOptionsChanged"], actions: [zcl::exposes_changed()] },
            ],
        }),
        tuya::magic_packet(),
        extend(#{
            configure: [
                set_zones(#{}),
                zcl::command("genBasic", "tuyaSetup", #{}, #{ disable_default_response: true, endpoint: 1 }),
            ],
        }),
        quirk_checkin_interval(21600),
    ],
});
