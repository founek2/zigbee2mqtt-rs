// Tuya TS0601_din — Zigbee smart energy meter DDS238-2 Zigbee
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_din").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_byzdayie" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_fsb6zw01" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ewxhg6o9" },
    ],
    model: "TS0601_din",
    vendor: "Tuya",
    description: "Zigbee smart energy meter DDS238-2 Zigbee",

    exposes: [
        e::switch_().set_access("state", access::STATE_SET),
        e::voltage(),
        e::power(),
        e::current(),
        e::energy(),
    ],

    from_zigbee: [tuya::fz_dinrail_switch()],
    to_zigbee: [tuya::tz_legacy_switch_state()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
    ],
});
