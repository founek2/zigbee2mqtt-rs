// Tuya TS0601_cover_2 — Curtain motor or roller blind motor with fixed speed
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_cover_2").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_eegnwoyw" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_fu14oapz" },
        #{ model_id: "TS0105", manufacturer_name: "_TZE600_ogyg1y6b" },
    ],
    model: "TS0601_cover_2",
    vendor: "Tuya",
    description: "Curtain motor or roller blind motor with fixed speed",
    white_label: [
        #{ vendor: "Zemismart", model: "BCM100DB", description: "Curtain Motor", fingerprint: [#{ manufacturer_name: "_TZE200_eegnwoyw" }] },
        #{ vendor: "Nova Digital", model: "ZBCMR-01", description: "Roller Blind Motor", fingerprint: [#{ manufacturer_name: "_TZE600_ogyg1y6b" }] },
    ],

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
    ],

    from_zigbee: [tuya::fz_legacy_cover()],
    to_zigbee: [tuya::tz_legacy_cover_control()],
});
