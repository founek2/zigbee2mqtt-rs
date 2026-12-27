// Nue / 3A ZW-EU-4C — Zigbee smart curtain switch
// Port of the zigbee-herdsman-converters definition (src/devices/nue_3a.ts, "ZW-EU-4C").

device(#{
    zigbee_model: ["LXN59-CS27LX1.0"],
    model: "ZW-EU-4C",
    vendor: "Nue / 3A",
    description: "Zigbee smart curtain switch",
    disable_default_response: true,

    exposes: [
        e::cover().with_position(),
        e::enum_("moving", access::STATE, ["UP", "STOP", "DOWN"]),
    ],

    from_zigbee: [fz::cover_position_tilt(), #{ cluster: "genOnOff", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| if msg.data.onOff == () { () } else { #{ state: if msg.data.onOff == 1 { "CLOSE" } else { "OPEN" } } } }, #{ cluster: "closuresWindowCovering", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let result = #{};
               if msg.data.tuyaMovingState != () {
                   result.moving = get_from_lookup(msg.data.tuyaMovingState, #{ "0": "DOWN", "1": "UP", "2": "STOP" });
               }
               result
           } }],
    to_zigbee: [tz::cover_state(), tz::cover_position_tilt()],

    extend: [
        tuya::cover_cluster(),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        zcl::bind("closuresWindowCovering", #{ endpoint: 1 }),
        reporting::current_position_lift_percentage(#{ endpoint: 1 }),
        zcl::set_power_source("Mains (single phase)"),
    ],
});
