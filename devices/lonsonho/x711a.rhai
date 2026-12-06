// Lonsonho X711A — 1 gang switch
// Port of the zigbee-herdsman-converters definition (src/devices/lonsonho.ts, "X711A").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_8vxj8khv" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_7tdtqgwv" },
    ],
    model: "X711A",
    vendor: "Lonsonho",
    description: "1 gang switch",
    white_label: [
        #{ vendor: "Moes", model: "WS-EUB1-ZG" },
        #{ vendor: "Moes", model: "ZTS-EUB1" },
    ],

    exposes: [
        e::switch_().set_access("state", access::STATE_SET),
    ],

    from_zigbee: [tuya::fz_legacy_switch()],
    to_zigbee: [tuya::tz_legacy_switch_state()],
});
