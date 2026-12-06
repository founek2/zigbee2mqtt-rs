// Somgoms SM-1CTW-EU — Curtain switch
// Port of the zigbee-herdsman-converters definition (src/devices/somgoms.ts, "SM-1CTW-EU").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_sbordckq" },
    ],
    model: "SM-1CTW-EU",
    vendor: "Somgoms",
    description: "Curtain switch",

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
    ],

    from_zigbee: [tuya::fz_legacy_cover()],
    to_zigbee: [tuya::tz_legacy_cover_control(), tuya::tz_legacy_cover_options()],
});
