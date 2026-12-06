// Smartwings WM25L-Z — Roller shade
// Port of the zigbee-herdsman-converters definition (src/devices/smartwings.ts, "WM25L-Z").

device(#{
    zigbee_model: ["WM25/L-Z"],
    model: "WM25L-Z",
    vendor: "Smartwings",
    description: "Roller shade",

    exposes: [
        e::cover().with_position(),
        e::battery(),
    ],

    from_zigbee: [fz::cover_position_tilt(#{ cover_inverted: true }), fz::battery(#{ dont_divide_percentage: true })],
    to_zigbee: [tz::cover_state(), tz::cover_position_tilt(#{ cover_inverted: true })],

    extend: [
        force_power_source("Battery"),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("closuresWindowCovering", #{ endpoint: 1 }),
    ],
});
