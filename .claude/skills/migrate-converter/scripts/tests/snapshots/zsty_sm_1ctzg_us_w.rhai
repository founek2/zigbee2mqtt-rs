// Somgoms ZSTY-SM-1CTZG-US-W — Curtain switch
// Port of the zigbee-herdsman-converters definition (src/devices/somgoms.ts, "ZSTY-SM-1CTZG-US-W").

device(#{
    zigbee_model: ["bordckq"],
    model: "ZSTY-SM-1CTZG-US-W",
    vendor: "Somgoms",
    description: "Curtain switch",

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
    ],

    from_zigbee: [tuya::fz_legacy_cover()],
    to_zigbee: [tuya::tz_legacy_cover_control(), tuya::tz_legacy_cover_options()],
});
