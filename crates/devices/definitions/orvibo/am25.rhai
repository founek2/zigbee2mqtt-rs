// ORVIBO AM25 — Smart blind controller
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "AM25").

device(#{
    zigbee_model: ["2a103244da0b406fa51410c692f79ead"],
    model: "AM25",
    vendor: "ORVIBO",
    description: "Smart blind controller",

    exposes: [
        e::cover().with_position(),
        e::battery(),
    ],

    from_zigbee: [fz::cover_position_tilt(), fz::battery()],
    to_zigbee: [tz::cover_state(), tz::cover_position_tilt()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("closuresWindowCovering", #{ endpoint: 1 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1 }),
        reporting::current_position_lift_percentage(#{ endpoint: 1 }),
        zcl::set_power_source("Battery"),
    ],
});
