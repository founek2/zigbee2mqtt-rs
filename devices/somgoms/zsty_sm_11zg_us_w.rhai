// Somgoms ZSTY-SM-11ZG-US-W — 1 gang switch
// Port of the zigbee-herdsman-converters definition (src/devices/somgoms.ts, "ZSTY-SM-11ZG-US-W").

device(#{
    zigbee_model: ["tdtqgwv"],
    model: "ZSTY-SM-11ZG-US-W",
    vendor: "Somgoms",
    description: "1 gang switch",

    exposes: [
        e::switch_().set_access("state", access::STATE_SET),
    ],

    from_zigbee: [tuya::fz_legacy_switch()],
    to_zigbee: [tuya::tz_legacy_switch_state()],
});
