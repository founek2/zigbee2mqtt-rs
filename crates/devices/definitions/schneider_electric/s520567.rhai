// Schneider Electric S520567 — Wiser Odace roller shutter switch (S520567W)
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "S520567").

const SCHNEIDER = #{ manufacturer_code: 4190, endpoint: 21 };
const TILT_DURATION = "Duration in seconds for shutter tilt movement (0.01s precision) (Default: 1)";

// switchActions: bit 0 is the tilt control, bit 1 the buttons
fn switch_actions(child_lock, tilt_lock) {
    (if tilt_lock == "LOCK" { 0 } else { 1 }) + (if child_lock == "LOCK" { 0 } else { 2 })
}

fn read_switch_actions() {
    zcl::read("manuSpecificSchneiderLightSwitchConfiguration", ["switchActions"], global::SCHNEIDER)
}

fn write_switch_actions(actions) {
    zcl::write("manuSpecificSchneiderLightSwitchConfiguration", [["switchActions", actions]], global::SCHNEIDER)
}

fn no_tilt_changed(meta) {
    let no_tilt = meta.options.no_tilt == true;
    if store_get(meta, "no_tilt", false) == no_tilt { return []; }
    store_put(meta, "no_tilt", no_tilt);
    let cover = #{ manufacturer_code: 4190, endpoint: 5 };
    let actions = switch_actions(meta.state.child_lock, if no_tilt { "LOCK" } else { "UNLOCK" });
    // one step: a failure ends it
    zcl::computed(|meta| [
        zcl::read("closuresWindowCovering", ["tiltOpenCloseAndStepTime"], cover),
        zcl::write("closuresWindowCovering", [["tiltOpenCloseAndStepTime", if no_tilt { 0 } else { 10 }]], cover),
        zcl::read("closuresWindowCovering", ["tiltOpenCloseAndStepTime"], cover),
        read_switch_actions(),
        write_switch_actions(actions),
        read_switch_actions(),
    ])
}

device(#{
    zigbee_model: ["NHPB/SHUTTER/1"],
    model: "S520567",
    vendor: "Schneider Electric",
    description: "Wiser Odace roller shutter switch (S520567W)",
    ota: true,

    options: [
        e::binary("no_tilt", access::SET, true, false).with_description("Disable tilt functionality, updating this setting will reset the values of tilt_duration and tilt_lock. (default: false)").with_category("config").with_homeassistant(#{ "icon": "mdi:arrow-up-down" }),
    ],

    exposes: |device, options| {
        let tilt = options.no_tilt != true;
        let exposes = [if tilt { e::cover().with_position().with_tilt() } else { e::cover().with_position() }];
        exposes.push(e::binary("reversed", access::ALL, true, false).with_category("config")
            .with_description("Reverse motor direction (window covering mode bit 0)")
            .with_homeassistant(#{ icon: "mdi:swap-vertical" }));
        exposes.push(e::binary("child_lock", access::ALL, "LOCK", "UNLOCK").with_description("Enables/disables physical input on the device"));
        if tilt {
            exposes.push(e::binary("tilt_lock", access::ALL, "LOCK", "UNLOCK").with_category("config")
                .with_description("Disable or enable tilt control on the physical switch button")
                .with_homeassistant(#{ icon: "mdi:lock" }));
        }
        exposes
    },

    from_zigbee: [
        fz::cover_position_tilt(#{ cover_inverted: true }),
        #{ cluster: "closuresWindowCovering", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let mode = msg.data.windowCoveringMode;
               if mode != () { #{ reversed: (mode & 1) != 0 } }
           } },
        #{ cluster: "manuSpecificSchneiderLightSwitchConfiguration", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let actions = msg.data.switchActions;
               if actions != () {
                   #{ child_lock: if actions in [0, 1] { "LOCK" } else { "UNLOCK" }, tilt_lock: if actions in [0, 2] { "LOCK" } else { "UNLOCK" } }
               }
           } },
    ],
    to_zigbee: [
        tz::cover_state(),
        tz::cover_position_tilt(#{ cover_inverted: true }),
        #{ key: ["reversed"],
           convert_set: |key, value, meta| {
               if type_of(value) != "bool" { throw "reversed must be a boolean"; }
               zcl::read_then(zcl::read("closuresWindowCovering", [0x0017], #{ endpoint: 5 }), |values, meta| {
                   let mode = if values.windowCoveringMode == () { 0 } else { values.windowCoveringMode };
                   mode = if value { mode | 1 } else { mode & 0xfe };
                   #{ actions: [zcl::write("closuresWindowCovering", 0x0017, "bitmap8", mode, #{ endpoint: 5 })], state: #{ reversed: value } }
               })
           },
           convert_get: |key, meta| [zcl::read("closuresWindowCovering", [0x0017], #{ endpoint: 5 })] },
        #{ key: ["child_lock"],
           convert_set: |key, value, meta| #{ actions: [write_switch_actions(switch_actions(value, meta.state.tilt_lock))], state: #{ child_lock: value } },
           convert_get: |key, meta| [read_switch_actions()] },
        #{ key: ["tilt_lock"],
           convert_set: |key, value, meta| #{ actions: [write_switch_actions(switch_actions(meta.state.child_lock, value))], state: #{ tilt_lock: value } },
           convert_get: |key, meta| [read_switch_actions()] },
    ],

    extend: [
        // The device keeps the tilt duration and the locks when the option `no_tilt` changes: they are set
        // anew. Whether it was on is kept since the start (herdsman compares it with the old options).
        extend(#{ on_event: [
            #{ events: ["start"], actions: |event, meta| store_put(meta, "no_tilt", meta.options.no_tilt == true) },
            #{ events: ["deviceOptionsChanged"], actions: |event, meta| no_tilt_changed(meta) },
        ] }),
        identify(),
        device_endpoints(#{ endpoints: [["cover", 5], ["switch", 21]], multi_endpoint_skip: ["state", "position", "tilt", "cover_mode"] }),
        custom_cluster("manuSpecificSchneiderLightSwitchConfiguration", 65303, #{ "ledIndication": #{ id: 0, type: 48, write: true, max: 255 }, "upSceneID": #{ id: 16, type: 32, write: true, max: 255 }, "upGroupID": #{ id: 17, type: 33, write: true, max: 65535 }, "downSceneID": #{ id: 32, type: 32, write: true, max: 255 }, "downGroupID": #{ id: 33, type: 33, write: true, max: 65535 }, "switchActions": #{ id: 1, type: 48, write: true, max: 255 } }, #{ manufacturer_code: 4190 }),
        custom_cluster("closuresWindowCovering", 258, #{ "liftDriveUpTime": #{ id: 57364, type: 33, manufacturer_code: 4190, write: true, min: 0, max: 3000, "default": 1200 }, "liftDriveDownTime": #{ id: 57365, type: 33, manufacturer_code: 4190, write: true, min: 0, max: 3000, "default": 1200 }, "tiltOpenCloseAndStepTime": #{ id: 57366, type: 33, manufacturer_code: 4190, write: true, min: 0, max: 3000, "default": 100 } }),
        enum_lookup(#{ name: "indicator_mode", lookup: [["consistent_with_load", 0], ["always_on", 1], ["reverse_with_load", 2], ["always_off", 3]], cluster: "manuSpecificSchneiderLightSwitchConfiguration", attribute: "ledIndication", description: "Set Indicator Mode.", endpoint_name: "switch", entity_category: "config" }),
        numeric(#{ name: "lift_duration_up", cluster: "closuresWindowCovering", attribute: "liftDriveUpTime", unit: "s", value_min: 0, value_max: 300, value_step: 0.1, scale: 10, description: "Duration in seconds for shutter upward movement (0.1s precision) (Default: 120)", manufacturer_code: 4190 }),
        numeric(#{ name: "lift_duration_down", cluster: "closuresWindowCovering", attribute: "liftDriveDownTime", unit: "s", value_min: 0, value_max: 300, value_step: 0.1, scale: 10, description: "Duration in seconds for shutter downward movement (0.1s precision) (Default: 120)", manufacturer_code: 4190 }),
        without_exposes(numeric(#{ name: "tilt_duration", cluster: "closuresWindowCovering", attribute: "tiltOpenCloseAndStepTime", unit: "s", value_min: 0, value_max: 30, value_step: 0.01, scale: 100, description: TILT_DURATION, manufacturer_code: 4190 })),
        extend(#{ exposes: |device, options| if options.no_tilt == true { [] } else {
            [e::numeric("tilt_duration", access::ALL).with_description(global::TILT_DURATION).with_unit("s").with_value_min(0).with_value_max(30).with_value_step(0.01)]
        } }),
    ],

    configure: [
        zcl::bind("closuresWindowCovering", #{ endpoint: 5 }),
        reporting::current_position_lift_percentage(#{ endpoint: 5 }),
        reporting::current_position_tilt_percentage(#{ endpoint: 5 }),
        zcl::read("closuresWindowCovering", ["windowCoveringMode"], #{ endpoint: 5 }),
        zcl::read("closuresWindowCovering", ["liftDriveUpTime", "liftDriveDownTime", "tiltOpenCloseAndStepTime"], #{ manufacturer_code: 4190, endpoint: 5 }),
        zcl::read("manuSpecificSchneiderLightSwitchConfiguration", ["ledIndication", "switchActions"], #{ manufacturer_code: 4190, endpoint: 21 }),
    ],
});
