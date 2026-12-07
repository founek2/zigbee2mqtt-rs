// Tuya M3TYW-2.0-13 — Longsam M3 curtain motor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "M3TYW-2.0-13").

// tzLocal.invert_cover_percent_fix: the position inverted with the cover_position_percent_fix
// option, then legacy.toZigbee.tuya_cover_control
fn invert_cover_percent_fix() {
    #{ key: ["state", "position"],
       convert_set: |key, value, meta| {
           let v = if key == "position" && meta.options.cover_position_percent_fix == true {
               100 - to_number(value, key)
           } else {
               value
           };
           tuya::tz_legacy_cover_control().convert_set(key, v, meta)
       } }
}

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_xu4a5rhj" },
    ],
    model: "M3TYW-2.0-13",
    vendor: "Tuya",
    description: "Longsam M3 curtain motor",

    options: [
        e::binary("cover_position_percent_fix", access::SET, true, false).with_description("Fixes inverted cover position values on affected modules when enabled (default false)."),
    ],

    exposes: [
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::composite("options", "options", access::STATE_SET).with_feature(e::numeric("motor_speed", access::STATE_SET).with_description("Motor speed").with_value_min(0).with_value_max(255)).with_feature(e::binary("reverse_direction", access::STATE_SET, true, false).with_description("Reverse the motor direction")),
    ],

    from_zigbee: [tuya::fz_legacy_cover()],
    to_zigbee: [invert_cover_percent_fix(), tuya::tz_legacy_cover_options()],
});
