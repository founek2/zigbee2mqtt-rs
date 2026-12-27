// Shade Control MC-02 — Automate shades and blinds with beaded chains
// Port of the zigbee-herdsman-converters definition (src/devices/shade_control.ts, "MC-02").

device(#{
    zigbee_model: ["SC-02"],
    model: "MC-02",
    vendor: "Shade Control",
    description: "Automate shades and blinds with beaded chains",

    exposes: [
        e::battery(),
        e::cover().with_position(),
    ],

    from_zigbee: [fz::battery(), fz::cover_position_tilt()],
    to_zigbee: [tz::cover_state(), tz::cover_position_tilt()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("closuresWindowCovering", #{ endpoint: 1 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1 }),
        reporting::current_position_lift_percentage(#{ endpoint: 1 }),
        zcl::set_power_source("Battery"),
    ],
});
