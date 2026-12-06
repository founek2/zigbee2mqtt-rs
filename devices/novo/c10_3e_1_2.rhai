// Novo C10-3E-1.2 — Curtain switch
// Port of the zigbee-herdsman-converters definition (src/devices/novo.ts, "C10-3E-1.2").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_swhwv3k3" },
    ],
    model: "C10-3E-1.2",
    vendor: "Novo",
    description: "Curtain switch",

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
    ],

    from_zigbee: [tuya::fz_legacy_cover()],
    to_zigbee: [tuya::tz_legacy_cover_control(), tuya::tz_legacy_cover_options()],
});
