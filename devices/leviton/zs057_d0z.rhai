// Leviton ZS057-D0Z — Wall switch, 0-10V dimmer, 120-277V, Lumina™ RF
// Port of the zigbee-herdsman-converters definition (src/devices/leviton.ts, "ZS057-D0Z").

device(#{
    zigbee_model: ["ZS057"],
    model: "ZS057-D0Z",
    vendor: "Leviton",
    description: "Wall switch, 0-10V dimmer, 120-277V, Lumina™ RF",
    disable_default_response: true,

    exposes: [
        e::numeric("ballast_minimum_level", access::ALL).with_description("Specifies the minimum brightness value").with_value_min(1).with_value_max(254),
        e::numeric("ballast_maximum_level", access::ALL).with_description("Specifies the maximum brightness value").with_value_min(1).with_value_max(254),
    ],

    from_zigbee: [#{ cluster: "genLevelCtrl", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let level = msg.data.currentLevel;
               if level == () { return (); }
               let result = #{};
               result[postfix_with_endpoint_name("state", msg, meta)] = if level > 0 { "ON" } else { "OFF" };
               result
           } }, fz::lighting_ballast_configuration()],
    to_zigbee: [tz::ballast_config()],

    extend: [
        light(#{ effect: false, configure_reporting: true }),
    ],
});
