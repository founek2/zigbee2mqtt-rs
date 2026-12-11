// HOBEIAN ZG-101Z/D — Smart knob
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-101Z/D").

device(#{
    fingerprint: [
        #{ model_id: "TS004F", manufacturer_name: "_TZ3000_abrsvsou", app_version: 145, priority: 1 },
    ],
    model: "ZG-101Z/D",
    vendor: "HOBEIAN",
    description: "Smart knob",

    exposes: [
        e::action(["rotate_left", "rotate_right"]),
        e::enum_("operation_mode", access::ALL, ["command", "event"]).with_description("Operation mode: \"command\" - for group control, \"event\" - for clicks"),
    ],

    from_zigbee: [tuya::fz_multi_action(), fz::battery(), tuya::fz_operation_mode()],

    extend: [
        tuya::base(),
        battery(),
        tuya::magic_packet(),
    ],
});
