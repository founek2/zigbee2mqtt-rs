// Sprut.device Bed.box — Sprut bed.box ergomotion controller
// Port of the zigbee-herdsman-converters definition (src/devices/sprut.ts, "Bed.box").

device(#{
    zigbee_model: ["Bed.box"],
    model: "Bed.box",
    vendor: "Sprut.device",
    description: "Sprut bed.box ergomotion controller",

    extend: [
        device_endpoints(#{ endpoints: [["light", 1], ["head_control", 2], ["foot_control", 3], ["head_massage_intensity", 4], ["foot_massage_intensity", 5], ["massage_duration", 6], ["flat", 7], ["zero_gravity", 8], ["reading", 9], ["tv", 10], ["head_feedback", 11], ["foot_feedback", 12], ["clear_angles_settings", 16], ["massage", 21], ["anti_snoring", 24], ["move", 26], ["stop", 27]] }),
        numeric(#{ name: "head_position", endpoint_names: ["head_control"], cluster: "genMultistateInput", attribute: "presentValue", description: "Head position (0-100%)", value_min: 0, value_max: 100, unit: "%", reporting: #{ min: 1, max: 100, change: 1 } }),
        numeric(#{ name: "foot_position", endpoint_names: ["foot_control"], cluster: "genMultistateInput", attribute: "presentValue", description: "Foot position (0-100%)", value_min: 0, value_max: 100, unit: "%", reporting: #{ min: 1, max: 100, change: 1 } }),
        numeric(#{ name: "current_head_position", endpoint_names: ["head_feedback"], cluster: "genMultistateOutput", attribute: "presentValue", description: "Current head position", access: "STATE_GET", unit: "%" }),
        numeric(#{ name: "current_foot_position", endpoint_names: ["foot_feedback"], cluster: "genMultistateOutput", attribute: "presentValue", description: "Current foot position", access: "STATE_GET", unit: "%" }),
        enum_lookup(#{ name: "head_massage_intensity", endpoint_name: "head_massage_intensity", cluster: "genMultistateInput", attribute: "presentValue", description: "Head massage intensity (0-6)", lookup: [["off", 0], ["one", 1], ["two", 2], ["three", 3], ["four", 4], ["five", 5]] }),
        enum_lookup(#{ name: "foot_massage_intensity", endpoint_name: "foot_massage_intensity", cluster: "genMultistateInput", attribute: "presentValue", description: "Foot massage intensity (0-6)", lookup: [["off", 0], ["one", 1], ["two", 2], ["three", 3], ["four", 4], ["five", 5]] }),
        enum_lookup(#{ name: "massage_duration", endpoint_name: "massage_duration", cluster: "genMultistateInput", attribute: "presentValue", description: "Massage duration (0=off, 1=10min, 2=20min, 3=30min)", lookup: [["off", 0], ["ten_min", 1], ["twenty_min", 2], ["thirty_min", 3]] }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["light"], description: "Backlight" }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["flat"], description: "Flat mode" }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["zero_gravity"], description: "Zero gravity mode" }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["reading"], description: "Reading mode" }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["tv"], description: "TV mode" }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["clear_angles_settings"], description: "Clear angle settings" }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["massage"], description: "Massage" }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["anti_snoring"], description: "Anti snoring mode" }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["move"], description: "Move" }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["stop"], description: "Stop" }),
    ],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        // the position endpoints report genMultistateInput, the feedback endpoints genMultistateOutput
        zcl::computed(|meta| {
            let steps = [];
            for ep in meta.device.endpoints {
                if ep.id >= 2 && ep.id <= 6 { steps.push(zcl::bind("genMultistateInput", #{ endpoint: ep.id })); }
                if ep.id == 11 || ep.id == 12 { steps.push(zcl::bind("genMultistateOutput", #{ endpoint: ep.id })); }
            }
            steps
        }),
    ],
});
