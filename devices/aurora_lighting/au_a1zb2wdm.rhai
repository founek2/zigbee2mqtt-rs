// Aurora Lighting AU-A1ZB2WDM — AOne 250W smart rotary dimmer module
// Port of the zigbee-herdsman-converters definition (src/devices/aurora_lighting.ts, "AU-A1ZB2WDM").

device(#{
    zigbee_model: ["WallDimmerMaster"],
    model: "AU-A1ZB2WDM",
    vendor: "Aurora Lighting",
    description: "AOne 250W smart rotary dimmer module",

    exposes: [
        e::binary("backlight_led", access::STATE_SET, "ON", "OFF").with_description("Enable or disable the blue backlight LED"),
    ],
    to_zigbee: [#{ key: ["backlight_led"],
           // the backlight LED is endpoint 3
           convert_set: |key, value, meta| {
               assert_string(value, "backlight_led");
               let state = value.to_lower();
               if !["toggle", "off", "on"].contains(state) { throw `'${state}' not allowed, choose between: toggle,off,on`; }
               #{ actions: [zcl::command("genOnOff", state, #{}, #{ endpoint: 3 })], state: #{ backlight_led: state.to_upper() } }
           } }],

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
