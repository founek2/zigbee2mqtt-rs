// BSEED BSEED_TS0601_cover — Zigbee curtain switch
// Port of the zigbee-herdsman-converters definition (src/devices/bseed.ts, "BSEED_TS0601_cover").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_yenbr4om" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_bdblidq3" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_bdblidq3" },
    ],
    model: "BSEED_TS0601_cover",
    vendor: "BSEED",
    description: "Zigbee curtain switch",

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
    ],

    from_zigbee: [tuya::fz_legacy_cover()],
    to_zigbee: [tuya::tz_legacy_cover_control()],
});
